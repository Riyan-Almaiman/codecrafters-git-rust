#[allow(unused_imports)]
use std::env;
#[allow(unused_imports)]
use std::fs;
mod cli;
use anyhow::Ok;
use anyhow::Result;
mod repository;
use crate::cli::Cli;
use crate::repository::Repository;
mod commands;
mod blob_object;
mod utils;
fn main() -> Result<()> {
    let cli = Cli::new();
    let mut  repo =  Repository::init();
    let command = cli.command;
    command.run(&mut repo)?;

    
    Ok(())
}
