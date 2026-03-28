use std::fs;

use clap::Parser;

use crate::commands::RepositoryCommand;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: RepositoryCommand,
}

impl Cli {
    
        pub fn new() -> Self {
              Cli::parse()
        }

     
}