

use std::path::PathBuf;

use anyhow::{Result, bail};

use crate::{ repository::Repository, source_file::SourceFile};
#[derive(Debug)]

pub struct HashObject;

impl HashObject {
    pub fn hash_object(repo: &mut Repository, file_path: &str) -> Result<()> {
        let source_file = SourceFile::new(file_path)?;
        let hash = repo.create_blob(&source_file)?;
        print!("{}", hash);
        Ok(())
    }
}
