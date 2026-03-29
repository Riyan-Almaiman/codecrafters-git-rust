use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::path::PathBuf;
use std::{fs::File, io::Read};

use anyhow::{Result, bail};
use flate2::Compression;
use flate2::write::ZlibEncoder;

pub enum ObjectFile {
    Blob {
        hash: String,
        contents: String,
        size: u64,
    },
    Tree {
        hash: String,
        size: u64,
        entries: Vec<TreeEntry>,
    },
}
pub struct TreeEntry {
    pub mode: EntryMode,
    pub name: String,
    pub hash: String,
}

impl ObjectFile {
    pub fn read_object(hash: &str, contents: &[u8]) -> Result<ObjectFile> {
        let null_pos = contents.iter().position(|&b| b == b'\0').unwrap();

        let header = str::from_utf8(&contents[..null_pos])?;
        let pos: usize = header.chars().position(|b| b == ' ').unwrap();
       

        let size = str::from_utf8(&contents[4..4 + null_pos])?.parse()?;
        let data = if null_pos + 1 < contents.len() {
            &contents[null_pos + 1..]
        } else {
            &[]
        };
        let object = match &contents[..null_pos] {
            b"tree " => Self::Tree {
                hash: hash.to_string(),
                size: size,
                entries: Self::parse_tree(data)?,
            },
            b"blob " => Self::Blob {
                hash: hash.to_string(),
                contents: str::from_utf8(data)?.to_string(),
                size,
            },
            _ => bail!("invalid blob"),
        };

        Ok(object)
    }

    fn parse_tree(contents: &[u8]) -> Result<Vec<TreeEntry>> {
        let mut entries = Vec::new();
        if contents.is_empty() {
            bail!("empty tree object")
        }
        let mut scratch: Vec<u8> = Vec::new();
        let mut bytes = contents.iter();
        while let Some(byte) = bytes.next() {
            if *byte == b'\0' {
                let hash_bytes: Vec<_> = bytes.by_ref().take(20).copied().collect();
                let hash = hex::encode(&hash_bytes);
                let pos: usize = scratch.iter().position(|b| *b == b' ').unwrap();
                let mode = EntryMode::get_mode(str::from_utf8(&scratch[..pos])?)?;
                let name = str::from_utf8(&scratch[pos + 1..])?;
                entries.push(TreeEntry {
                    hash: hash,
                    mode: mode,
                    name: name.to_string(),
                });
                scratch.clear();
            } else {
                scratch.push(*byte);
            }
        }

        Ok(entries)
    }

    pub fn format_blob(contents: &[u8], size: u64) -> Vec<u8> {
        let prefix = b"blob ";
        let null_byte: &[u8] = "\0".as_bytes();
        let blob = [prefix, size.to_string().as_bytes(), null_byte, &contents].concat();
        blob
    }
}

pub enum EntryMode {
    RegularFile(String),
    ExecutableFile(String),
    SymbolicLink(String),
    Directory(String),
}
impl EntryMode {
    pub fn get_mode(code: &str) -> Result<Self> {
        let mode = match code {
            "100644" => Self::RegularFile("100644".to_string()),
            "100755" => Self::ExecutableFile("100755".to_string()),
            "120000" => Self::SymbolicLink("120000".to_string()),
            "40000" => Self::Directory("40000".to_string()),
            _ => bail!("Invalid mode"),
        };

        Ok(mode)
    }
}
