

use std::{fs, path::PathBuf};

use anyhow::{Result, bail};

use crate::{ blob_object::ObjectFile, repository::Repository, utils};
#[derive(Debug)]

pub struct LsTree;

impl LsTree {
    pub fn print_tree(repo: &mut Repository, hash: &str) -> Result<()> {
     
        let path = repo.parse_hash_path(hash)?;
        let obj = ObjectFile::parse_object_bytes(hash, &utils::read_decompressed_file(&path)?)?;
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
