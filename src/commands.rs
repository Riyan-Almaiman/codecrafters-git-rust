use std::env;

use anyhow::{Result, bail};
use clap::Subcommand;
mod clone;
use crate::{
    cli::Cli,
    commands::{cat_file::CatFile, clone::Clone, hash_object::HashObject, ls_tree::LsTree},
    repository::Repository,
};
mod cat_file;
mod hash_object;
mod ls_tree;
#[derive(Debug, Subcommand)]
pub enum RepositoryCommand {
    Init,
    CatFile {
        hash: Option<String>,
        #[arg(short = 'p')]
        print: bool,
    },
    HashObject {
        file_path: Option<String>,
        #[arg(short = 'w')]
        write: bool,
    },
    LsTree {
        hash: Option<String>,
        #[arg(long = "name-only")]
        name_only: bool,
    },
    #[command(name = "write-tree")]
    WriteTree,

    #[command(name = "commit-tree")]
    CommitTree {
        tree_hash: String,
        #[arg(short = 'p')]
        parent: Option<String>,
        #[arg(short = 'm')]
        message: Option<String>,
    },
    Clone {
        url: String,

        directory: Option<String>,
    },
}

impl RepositoryCommand {
    pub fn run(&self,  repo: &mut Repository) -> Result<()> {
        match self {
            RepositoryCommand::Init => {
                repo.init()?;
            }
            RepositoryCommand::CatFile { hash, print } => {
                if hash.is_none() {
                    bail!("No hash given");
                }

                CatFile::cat_file(repo, &hash.clone().unwrap())?;
            }
            RepositoryCommand::HashObject { file_path, write } => {
                HashObject::hash_object(repo, &file_path.clone().unwrap())?;
            }
            RepositoryCommand::LsTree { hash, name_only } => {
                LsTree::print_tree(repo, &hash.clone().unwrap())?;
            }
            RepositoryCommand::WriteTree => {
                let hash = repo.write_tree(env::current_dir()?)?;
                print!("{hash}")
            }
            RepositoryCommand::CommitTree {
                tree_hash,
                parent,
                message,
            } => {
                let hash = repo.commit_tree(tree_hash, parent.as_deref(), message.as_deref())?;
                print!("{hash}")
            }
            RepositoryCommand::Clone { url, directory } => {
                Clone::clone( url, directory.as_deref())?;
            }
        }

        Ok(())
    }
}
