

use anyhow::{Result, bail};

use crate::{ repository::Repository};
#[derive(Debug)]

pub struct CatFile;

impl CatFile {
    pub fn cat_file(repo: &mut Repository, hash: &str) -> Result<()> {
        let contents = repo.read_object_from_hash(hash)?;
        print!("{}", contents);
        Ok(())
    }
}
