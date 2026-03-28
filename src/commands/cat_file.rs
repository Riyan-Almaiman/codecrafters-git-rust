use std::{
    env,
    fs::{self, File},
    io::Read,
};

use anyhow::{Result, bail};

use crate::{cli::Cli, repository::Repository};
#[derive(Debug)]

pub struct CatFile;

impl CatFile {
    pub fn cat_file(repo: &mut Repository, hash: &str) -> Result<String> {
        if !repo.is_initialized() {
            bail!("No repo found")
        }
        let object_path = repo.objects_path.join(&hash[0..2]).join(&hash[2..]);
        if !object_path.exists() {
            bail!("Object not found");
        }
        let mut contents = String::new();
        let file = File::open(object_path);
        if let Ok(mut file) = file {
            file.read_to_string(&mut contents)?;
        }

        Ok(contents)
    }
}
