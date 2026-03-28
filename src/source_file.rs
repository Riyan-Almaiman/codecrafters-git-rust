use std::os::windows::fs::MetadataExt;
use std::{env, path::PathBuf};
use std::{
    fs::File,
    io::{BufReader, Read},
};

use anyhow::Result;
use bytes::buf;
use flate2::bufread::ZlibDecoder;

pub struct SourceFile {
    pub contents: Vec<u8>,
    pub size: u64,
}
impl SourceFile {
    pub fn new(path: &str) -> Result<Self> {
        let mut file = File::open(path)?;
        let mut contents = Vec::new();
        file.read_to_end(&mut contents)?;
        let size = file.metadata()?.file_size();
        Ok(Self { contents, size })
    }
}
