

use std::fs;

use anyhow::{Result, bail};
use flate2::read;

use crate::{ blob_object::ObjectFile, repository::Repository, utils};
#[derive(Debug)]

pub struct CatFile;

impl CatFile {
    pub fn cat_file(repo: &mut Repository, hash: &str) -> Result<()> {
        let path = repo.parse_hash_path(hash)?;
        let content = ObjectFile::parse_object_bytes(hash, &utils::read_decompressed_file(&path)?)? ;
        let content = match content {
            ObjectFile::Blob {  contents ,..} => contents,
            _=> bail!("not a blob")
        };
        print!("{}", str::from_utf8(&content)?);
        Ok(())
    }
}
