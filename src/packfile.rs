use std::{
    collections::HashMap,
    io::{Cursor, Read},
};

use anyhow::{Result, bail};
use flate2::{Decompress, FlushDecompress};

use crate::repository::{ObjectType, Repository};

pub struct PackFile {
    data: Vec<u8>,
}
pub enum ParsedObject {
    Full(ObjectType, Vec<u8>),
    RefDelta { base: [u8; 20], data: Vec<u8> },
    OfsDelta { offset: u64, data: Vec<u8> },
}
impl PackFile {
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    pub fn parse(&self) -> Result<Vec<(usize, ParsedObject)>> {
        let mut reader = Cursor::new(self.data.clone());

        // --- HEADER ---
        let mut header = [0u8; 12];
        reader.read_exact(&mut header)?;

        assert_eq!(&header[0..4], b"PACK");

        let num_objects = u32::from_be_bytes(header[8..12].try_into().unwrap());

        let mut objects = Vec::new();

   for _ in 0..num_objects {
    let pos = reader.position() as usize;

    let parsed = match self.read_object(&mut reader) {
        Ok(v) => v,
        Err(_) => break,
    };

    objects.push((pos, parsed));
}

        Ok(objects)
    }

     pub fn parse_full_objects(
        &self,
        repo: &Repository,
    ) -> Result<HashMap<String, (ObjectType, Vec<u8>)>> {
        let raw_objects = self.parse()?;

        let mut full_objects: HashMap<String, (ObjectType, Vec<u8>)> = HashMap::new();
        let mut ref_deltas = Vec::new();
        let mut ofs_deltas = Vec::new();
        let mut position_map = HashMap::new();

        // STEP 1: classify
        for (pos, parsed) in raw_objects {
            match parsed {
                ParsedObject::Full(obj_type, data) => {
                    let full = Repository::format_blob(
                        &data,
                        match obj_type {
                            ObjectType::Blob => "blob",
                            ObjectType::Tree => "tree",
                            ObjectType::Commit => "commit",
                            _ => continue,
                        },
                    )?;

                    let hash = repo.hash(&full);
                    position_map.insert(pos, hash.clone());
                    full_objects.insert(hash, (obj_type, data));
                }

                ParsedObject::RefDelta { base, data } => {
                    ref_deltas.push((base, data));
                }

                ParsedObject::OfsDelta { offset, data } => {
                    ofs_deltas.push((pos, offset, data));
                }
            }
        }

        // STEP 2: resolve deltas (multi-pass)
        let mut pending_ref = ref_deltas;
        let mut pending_ofs = ofs_deltas;

        loop {
            let mut progress = false;

            // --- REF ---
            let mut next_ref = Vec::new();
            for (base_hash_bytes, delta_data) in pending_ref {
                let base_hash = hex::encode(base_hash_bytes);

                if let Some((base_type, base_data)) = full_objects.get(&base_hash) {
                    let result = Self::apply_delta(base_data, &delta_data);

                    let full = Repository::format_blob(
                        &result,
                        match base_type {
                            ObjectType::Blob => "blob",
                            ObjectType::Tree => "tree",
                            ObjectType::Commit => "commit",
                            _ => continue,
                        },
                    )?;

                    let hash = repo.hash(&full);
                    full_objects.insert(hash, (*base_type, result));
                    progress = true;
                } else {
                    next_ref.push((base_hash_bytes, delta_data));
                }
            }
            pending_ref = next_ref;

            // --- OFS ---
            let mut next_ofs = Vec::new();
            for (current_pos, offset, delta_data) in pending_ofs {
                let base_pos = match current_pos.checked_sub(offset as usize) {
                    Some(p) => p,
                    None => continue,
                };

                let base_hash = match position_map.get(&base_pos) {
                    Some(h) => h.clone(),
                    None => {
                        next_ofs.push((current_pos, offset, delta_data));
                        continue;
                    }
                };

                if let Some((base_type, base_data)) = full_objects.get(&base_hash) {
                    let result = Self::apply_delta(base_data, &delta_data);

                    let full = Repository::format_blob(
                        &result,
                        match base_type {
                            ObjectType::Blob => "blob",
                            ObjectType::Tree => "tree",
                            ObjectType::Commit => "commit",
                            _ => continue,
                        },
                    )?;

                    let hash = repo.hash(&full);

                    position_map.insert(current_pos, hash.clone());
                    full_objects.insert(hash, (*base_type, result));
                    progress = true;
                } else {
                    next_ofs.push((current_pos, offset, delta_data));
                }
            }
            pending_ofs = next_ofs;

            if !progress {
                break;
            }
        }

        Ok(full_objects)
    }

    fn read_object(&self, reader: &mut Cursor<Vec<u8>>) -> Result<ParsedObject> {
        let (obj_type, size) = self.read_object_header(reader)?;

        match obj_type {
            ObjectType::OfsDelta => {
                let offset = self.read_ofs_delta_offset(reader)?;
                let data = self.read_zlib(reader, size)?;
                Ok(ParsedObject::OfsDelta { offset, data })
            }

            ObjectType::RefDelta => {
                let mut base = [0u8; 20];
                reader.read_exact(&mut base)?;
                let data = self.read_zlib(reader, size)?;
                Ok(ParsedObject::RefDelta { base, data })
            }

            _ => {
                let data = self.read_zlib(reader, size)?;
                Ok(ParsedObject::Full(obj_type, data))
            }
        }
    }
   pub fn apply_delta(base: &[u8], delta: &[u8]) -> Vec<u8> {
    let mut i = 0;

    fn read_varint(data: &[u8], i: &mut usize) -> usize {
        let mut result = 0;
        let mut shift = 0;

        loop {
            let byte = data[*i];
            *i += 1;

            result |= ((byte & 0x7f) as usize) << shift;

            if byte & 0x80 == 0 {
                break;
            }

            shift += 7;
        }

        result
    }

    let _base_size = read_varint(delta, &mut i);
    let result_size = read_varint(delta, &mut i);

    let mut out = Vec::with_capacity(result_size);

    while i < delta.len() {
        let opcode = delta[i];
        i += 1;

        if opcode & 0x80 != 0 {
            // COPY
            let mut offset = 0;
            let mut size = 0;

            if opcode & 0x01 != 0 {
                offset |= delta[i] as usize;
                i += 1;
            }
            if opcode & 0x02 != 0 {
                offset |= (delta[i] as usize) << 8;
                i += 1;
            }
            if opcode & 0x04 != 0 {
                offset |= (delta[i] as usize) << 16;
                i += 1;
            }
            if opcode & 0x08 != 0 {
                offset |= (delta[i] as usize) << 24;
                i += 1;
            }

            if opcode & 0x10 != 0 {
                size |= delta[i] as usize;
                i += 1;
            }
            if opcode & 0x20 != 0 {
                size |= (delta[i] as usize) << 8;
                i += 1;
            }
            if opcode & 0x40 != 0 {
                size |= (delta[i] as usize) << 16;
                i += 1;
            }

            if size == 0 {
                size = 0x10000;
            }

            out.extend_from_slice(&base[offset..offset + size]);
        } else {
            // INSERT
            let size = opcode as usize;
            out.extend_from_slice(&delta[i..i + size]);
            i += size;
        }
    }

    out
}
    fn read_zlib(&self, reader: &mut Cursor<Vec<u8>>, size: u64) -> Result<Vec<u8>> {
        let mut decompressor = Decompress::new(true);
        let mut output = Vec::with_capacity(size as usize);

        let mut input_buf = [0u8; 8192];

        while output.len() < size as usize {
            let pos_before = reader.position();

            let bytes_read = reader.read(&mut input_buf)?;
            if bytes_read == 0 {
                break;
            }

            let before_in = decompressor.total_in();

            decompressor.decompress_vec(
                &input_buf[..bytes_read],
                &mut output,
                FlushDecompress::None,
            )?;

            let consumed = (decompressor.total_in() - before_in) as usize;

            let unused = bytes_read - consumed;
            if unused > 0 {
                reader.set_position(pos_before + consumed as u64);
            }
        }

        Ok(output)
    }
    fn read_object_header<R: Read>(&self, reader: &mut R) -> Result<(ObjectType, u64)> {
        let mut buf = [0u8; 1];
        reader.read_exact(&mut buf)?;
        let byte = buf[0];

        let obj_type = match (byte >> 4) & 0b111 {
            1 => ObjectType::Commit,
            2 => ObjectType::Tree,
            3 => ObjectType::Blob,
            4 => ObjectType::Tag,
            6 => ObjectType::OfsDelta,
            7 => ObjectType::RefDelta,
            _ => bail!("invalid object type"),
        };

        let mut size = (byte & 0x0F) as u64;
        let mut shift = 4;

        let mut byte = byte;
        while byte & 0x80 != 0 {
            reader.read_exact(&mut buf)?;
            byte = buf[0];

            size |= ((byte & 0x7F) as u64) << shift;
            shift += 7;
        }

        Ok((obj_type, size))
    }

    fn read_ofs_delta_offset<R: Read>(&self, reader: &mut R) -> Result<u64> {
        let mut buf = [0u8; 1];
        reader.read_exact(&mut buf)?;
        let mut byte = buf[0];

        let mut offset = (byte & 0x7F) as u64;

        while byte & 0x80 != 0 {
            reader.read_exact(&mut buf)?;
            byte = buf[0];

            offset = ((offset + 1) << 7) | (byte & 0x7F) as u64;
        }

        Ok(offset)
    }
}
