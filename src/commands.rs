use anyhow::{Result, bail};
use clap::Subcommand;

use crate::{cli::Cli, commands::{cat_file::CatFile, init::Init}, repository::Repository};
mod init;
mod cat_file;

#[derive( Debug,Subcommand)]
pub enum Command {
    Init,
    CatFile {
        hash: Option<String>
    }
}

impl Command {
    pub fn run(&self, mut repo: &mut Repository) -> Result<()>{
        match self {
            Command::Init => Init.run(&mut repo),
            Command::CatFile { hash } => {
                    if hash.is_none() {
                        bail!("No hash given");
                    }
                   
                 let file_contents =    CatFile::cat_file(repo, &hash.clone().unwrap())?;

                 Ok(println!("{}", file_contents))
            }
        }
    }
}