use std::fs;

use clap::Parser;

use crate::commands::Command;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    
        pub fn new() -> Self {
              Cli::parse()
        }

     
}