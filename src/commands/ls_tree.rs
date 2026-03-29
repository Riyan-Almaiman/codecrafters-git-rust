

use std::{fs, path::PathBuf};

use anyhow::{Result, bail};

use crate::{ blob_object::ObjectFile, repository::Repository};
#[derive(Debug)]

pub struct LsTree;

impl LsTree {
    pub fn print_tree(repo: &mut Repository, hash: &str) -> Result<()> {
     
        let path = repo.parse_hash_path(hash)?;
        let contents = fs::read(path)?;
        let obj = ObjectFile::read_object(hash, &contents)?;
        match obj {
            ObjectFile::Tree {  entries , ..} => {
                    for entry in entries {
                        println!("{}", entry.name)
                    }
            }
            _=> bail!("Not a tree object")
        }
        Ok(())
    }
}
