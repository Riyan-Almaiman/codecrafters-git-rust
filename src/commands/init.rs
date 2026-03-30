use std::{env, fs};

use anyhow::{Ok, Result, bail};

use crate::{cli::Cli, repository::Repository};
#[derive(Debug)]

pub struct Init;

impl Init {
    pub fn run(&self, repo: &mut Repository) -> Result<()> {
        if repo.is_initialized() {
            bail!("Already intialized");
        }
        fs::create_dir(".git")?;

        fs::create_dir(".git/objects")?;
        fs::create_dir(".git/refs")?;

        fs::write(".git/HEAD", "ref: refs/heads/main\n")?;
        println!("Repository Initialized");
        Ok(())
    }
}
