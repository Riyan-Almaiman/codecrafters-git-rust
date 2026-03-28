use std::{env, path::PathBuf};
use std::{
    fs::File,
    io::{BufReader, Read},
};

use anyhow::Result;
use bytes::buf;
use flate2::bufread::ZlibDecoder;

pub fn decompress_file(file_path: PathBuf) -> Result<String> {
    let file = File::open(file_path)?;
    let mut buffer = String::new();
    let reader = BufReader::new(file);
    let mut zlib = ZlibDecoder::new(reader);
    zlib.read_to_string(&mut buffer)?;
    Ok(buffer)
}
