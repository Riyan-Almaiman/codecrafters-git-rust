

use std::{fs, path::PathBuf};

use anyhow::{Result, bail};

use crate::{ repository::Repository};
#[derive(Debug)]

pub struct HashObject;

impl HashObject {
    pub fn hash_object(repo: &mut Repository, file_path: &str) -> Result<()> {
        let contents = fs::read(PathBuf::from(file_path))?;
        let hash = repo.write_blob(&contents, contents.len() as u64)?;
        print!("{}", hash);
        Ok(())
    }
}
