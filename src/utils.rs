use std::{
    fs::{DirEntry, File},
    io::{BufWriter, Read, Write},
    path::PathBuf,
};

use anyhow::Result;
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};

pub fn write_compressed_file(path: &PathBuf, contents: &[u8]) -> Result<()> {
    let file = BufWriter::new(File::create(path)?);
    let mut zlib = ZlibEncoder::new(file, Compression::default());
    zlib.write_all(contents)?;
    zlib.finish()?;

    Ok(())
}
pub fn read_decompressed_file(path: &PathBuf) -> Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut decoder = ZlibDecoder::new(file);

    let mut contents = Vec::new();
    decoder.read_to_end(&mut contents)?;

    Ok(contents)
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name()
         .to_str()
         .map(|s| s.starts_with("."))
         .unwrap_or(false)
}
