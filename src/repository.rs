use chrono::Local;
use std::{
    env,
    fmt::format,
    fs::{self, File},
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Ok, Result, bail};
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};
use sha1::{Digest, Sha1};

use crate::{
    blob_object::{EntryMode, ObjectFile, TreeEntry},
    utils,
};

pub struct Repository {
    pub directory: PathBuf,
    pub objects_path: PathBuf,
    pub refs_path: PathBuf,
    pub head_file: PathBuf,
    pub is_initialized: bool,
}
impl Repository {
    pub fn init() -> Self {
        let current_dir = env::current_dir().unwrap().join(".git");
        let mut repo: Repository = Repository {
            directory: current_dir.clone(),
            objects_path: current_dir.clone().join("objects"),
            refs_path: current_dir.clone().join("refs"),
            head_file: current_dir.clone().join("HEAD"),
            is_initialized: false,
        };
        repo.is_initialized();
        repo
    }

    pub fn is_initialized(&mut self) -> bool {
        let mut is_initialized = false;

        if self.directory.exists()
            && self.head_file.exists()
            && self.refs_path.exists()
            && self.objects_path.exists()
        {
            is_initialized = true
        }
        self.is_initialized = is_initialized;
        is_initialized
    }

    //5efb9bc29c482e023e40e0a2b3b7e49cec842034
    pub fn commit_tree(
        &self,
        tree_hash: &str,
        parent_hash: Option<&str>,
        commit_message: Option<&str>,
    ) -> Result<String> {
        let mut contents = String::new();
         contents.push_str(format!("tree {}\n", tree_hash).as_str());
        if let Some(parent_hash) = parent_hash {
           contents.push_str( format!("parent {}\n", parent_hash).as_str());
        }
        let git_config = env::home_dir().unwrap().join(".gitconfig");
        let (name, email) = if let Some((name, email)) = Self::parse_gitconfig(&git_config)? {
            (name, email)
        } else {
            ("John Doe".to_string(), "john@example.com".to_string())
        };

        contents.push_str( format!("author {} <{}> {}\n", name, email, Self::git_timestamp()).as_str());

        contents.push_str(format!("committer {} <{}> {}\n", name, email, Self::git_timestamp()).as_str());
        contents.push('\n');

        let line5 = if let Some(commit) = commit_message {
            contents.push_str(commit);
        } else {
            contents.push_str("No message");
        };

       self.write_object("commit",contents.as_bytes() )

    }

    pub fn parse_hash_path(&self, hash: &str) -> Result<PathBuf> {
        if !self.is_initialized {
            bail!("No repo found")
        }
        Ok(self.objects_path.join(&hash[0..2]).join(&hash[2..]))
    }
    pub fn write_tree(&self, dir_path: PathBuf) -> Result<String> {
        let mut tree: Vec<_> = Vec::new();

        let entries = fs::read_dir(&dir_path)?;
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name().to_str().unwrap().to_string();
            if name.starts_with('.') {
                continue;
            }
            if entry.path().is_file() {
                let file_contents: Vec<u8> = fs::read(entry.path())?;

                tree.push(TreeEntry {
                    hash: self.write_object("blob", &file_contents)?,
                    name,
                    mode: EntryMode::get_mode_from_entry(entry)?,
                });
            } else if entry.path().is_dir() {
                tree.push(TreeEntry {
                    hash: self.write_tree(entry.path())?,
                    name,
                    mode: EntryMode::get_mode_from_entry(entry)?,
                });
            }
        }
        tree.sort_by(|a: &TreeEntry, b: &TreeEntry| a.name.cmp(&b.name));
        let object_contents = ObjectFile::entries_to_bytes(&tree)?;
        let hash = self.write_object("tree", &object_contents)?;
        Ok(hash)
    }

    pub fn write_object(&self, object_type: &str, contents: &[u8]) -> Result<String> {
        let blob = Self::format_blob(contents, object_type)?;
        let hash: String = self.hash(&blob);
        let hash_path = self.parse_hash_path(&hash)?;
        if let Some(parent) = hash_path.parent() {
            fs::create_dir_all(parent)?;
        }
        utils::write_compressed_file(&hash_path, &blob)?;

        Ok(hash)
    }
    pub fn format_blob(contents: &[u8], object_type: &str) -> Result<Vec<u8>> {
        let prefix = match object_type {
            "tree" => b"tree ".as_slice(),
            "blob" => b"blob ".as_slice(),
            "commit" => b"commit ".as_slice(),
            _ => bail!("invalid object type"),
        };
        let null_byte: &[u8] = "\0".as_bytes();
        let blob = [
            prefix,
            contents.len().to_string().as_bytes(),
            null_byte,
            &contents,
        ]
        .concat();
        Ok(blob)
    }
    pub fn hash(&self, contents: &[u8]) -> String {
        hex::encode(Sha1::digest(contents))
    }
    fn parse_gitconfig(path: &Path) -> Result<Option<(String, String)>> {
        let contents = fs::read_to_string(path)?;

        let mut in_user_section = false;
        let mut name: Option<String> = None;
        let mut email: Option<String> = None;

        for line in contents.lines() {
            let line = line.trim();

            // detect section
            if line.starts_with('[') && line.ends_with(']') {
                in_user_section = line == "[user]";
                continue;
            }

            if !in_user_section {
                continue;
            }

            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim();

                match key {
                    "name" => name = Some(value.to_string()),
                    "email" => email = Some(value.to_string()),
                    _ => {}
                }
            }
        }

        match (name, email) {
            (Some(n), Some(e)) => Ok(Some((n, e))),
            _ => Ok(None),
        }
    }
    fn git_timestamp() -> String {
        let now = Local::now();

        let timestamp = now.timestamp(); // seconds since epoch
        let offset = now.offset().local_minus_utc();

        let sign = if offset >= 0 { '+' } else { '-' };
        let offset = offset.abs();

        let hours = offset / 3600;
        let minutes = (offset % 3600) / 60;

        format!("{} {}{:02}{:02}", timestamp, sign, hours, minutes)
    }
}
