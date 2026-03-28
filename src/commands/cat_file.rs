use std::{
    env,
    fs::{self, File},
    io::{BufReader, Read},
};

use anyhow::{Result, bail};
use bytes::buf;
use flate2::bufread::ZlibDecoder;

use crate::{cli::Cli, repository::Repository, utils};
#[derive(Debug)]

pub struct CatFile;

impl CatFile {
    pub fn cat_file(repo: &mut Repository, hash: &str) -> Result<()> {
        let contents = repo.read_object_from_hash(hash)?;
        print!("{}", contents);
        Ok(())
    }
}
