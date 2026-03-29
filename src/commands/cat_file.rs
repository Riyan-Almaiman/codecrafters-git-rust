

use std::fs;

use anyhow::{Result, bail};
use flate2::read;

use crate::{ blob_object::ObjectFile, repository::Repository};
#[derive(Debug)]

pub struct CatFile;

impl CatFile {
    pub fn cat_file(repo: &mut Repository, hash: &str) -> Result<()> {
        let path = repo.parse_hash_path(hash)?;
        let content = ObjectFile::read_object(hash, &fs::read(path)?)? ;
        let content = match content {
            ObjectFile::Blob {  contents ,..} => contents,
            _=> bail!("not a blob")
        };
        print!("{}", content);
        Ok(())
    }
}
