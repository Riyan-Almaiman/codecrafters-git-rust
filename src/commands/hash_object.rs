

use std::{fs, path::PathBuf};

use anyhow::{Result, bail};

use crate::{ repository::Repository};
#[derive(Debug)]

pub struct HashObject;

impl HashObject {
    pub fn hash_object(repo: &mut Repository, file_path: &str) -> Result<()> {
                let file_contents: Vec<u8> = fs::read(PathBuf::from(file_path))?;

        let hash = repo.write_object( "blob", &file_contents)?;
        print!("{}", hash);
        Ok(())
    }
}
