use chrono::Local;
use std::{
    collections::HashMap,
    env,
    fs::{self},
    path::{Path, PathBuf},
};

use anyhow::{Ok, Result, bail};
use sha1::{Digest, Sha1};

use crate::{
    blob_object::{EntryMode, ObjectFile, TreeEntry},
    utils,
};
#[derive(Debug, Clone, Copy)]

pub enum ObjectType {
    Commit,
    Tree,
    Blob,
    Tag,
    OfsDelta,
    RefDelta,
}
#[derive(Debug)]
pub struct Repository {
    pub directory: PathBuf,
    pub git_folder: PathBuf,
    pub objects_path: PathBuf,
    pub refs_path: PathBuf,
    pub head_file: PathBuf,
    pub is_initialized: bool,
}
impl Repository {
    pub fn new(dir: &PathBuf) -> Self {
        let mut repo: Repository = Repository {
            directory: dir.clone(),
            git_folder: dir.clone().join(".git"),
            objects_path: dir.clone().join(".git/objects"),
            refs_path: dir.clone().join(".git/refs"),
            head_file: dir.clone().join(".git/HEAD"),
            is_initialized: false,
        };
        repo.is_initialized();
        repo
    }
    pub fn init(&mut self) -> Result<()> {
        if self.is_initialized() {
                    println!("Repository Already intialized");

           return  Ok(())
        }

        fs::create_dir(&self.git_folder)?;
        fs::create_dir(self.git_folder.join("objects"))?;
        fs::create_dir(self.git_folder.join("refs"))?;
        fs::write(self.git_folder.join("HEAD"), "ref: refs/heads/main\n")?;
        self.is_initialized = true;
        println!("Repository Initialized");
        Ok(())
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
            contents.push_str(format!("parent {}\n", parent_hash).as_str());
        }
        let git_config = env::home_dir().unwrap().join(".gitconfig");

        let (name, email) = Self::parse_gitconfig(&git_config)
            .unwrap_or_else(|_| ("John Doe".to_string(), "john@example.com".to_string()));

        contents
            .push_str(format!("author {} <{}> {}\n", name, email, Self::git_timestamp()).as_str());

        contents.push_str(
            format!("committer {} <{}> {}\n", name, email, Self::git_timestamp()).as_str(),
        );
        contents.push('\n');

        if let Some(commit_message) = commit_message {
            contents.push_str(commit_message);
        } else {
            contents.push_str("No Commit message");
        }
        contents.push('\n');

        self.write_object("commit", contents.as_bytes())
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
            let entry: fs::DirEntry = entry?;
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
        let object_contents: Vec<u8> = ObjectFile::entries_to_bytes(&tree)?;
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
    pub fn write_fetched_objects(
        &self,
        objects: &HashMap<String, (ObjectType, Vec<u8>)>,
    ) -> Result<()> {
        for (expected_hash, (object_type, data)) in objects {
            let object_type = match object_type {
                ObjectType::Blob => "blob",
                ObjectType::Tree => "tree",
                ObjectType::Commit => "commit",
                _ => continue,
            };

            let actual_hash = self.write_object(object_type, data)?;
            if &actual_hash != expected_hash {
                bail!("object hash mismatch: expected {}, got {}", expected_hash, actual_hash);
            }
        }

        Ok(())
    }
    pub fn update_head(&self, hash: &str) -> Result<()> {
        let head_ref = self.refs_path.join("heads").join("main");
        if let Some(parent) = head_ref.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(head_ref, format!("{}\n", hash))?;
        Ok(())
    }
    pub fn checkout_tree(
        &self,
        hash: &str,
        objects: &HashMap<String, (ObjectType, Vec<u8>)>,
        path: &std::path::Path,
    ) -> anyhow::Result<()> {
        if !objects.contains_key(hash) {
            println!("missing object {}", hash);
        }
        let Some((_, data)) = objects.get(hash) else {
            return Ok(());
        };
        let entries = ObjectFile::parse_tree(data)?;

        for entry in entries {
            let full_path = path.join(&entry.name);

            if let EntryMode::Directory(_) = entry.mode {
                std::fs::create_dir_all(&full_path)?;
                self.checkout_tree(&entry.hash, objects, &full_path)?;
            } else {
                if let Some((ObjectType::Blob, blob)) = objects.get(&entry.hash) {
                    std::fs::create_dir_all(full_path.parent().unwrap())?;
                    println!("writing {}", full_path.display());
                    std::fs::write(&full_path, blob)?;
                }
            }
        }

        Ok(())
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
    fn parse_gitconfig(path: &Path) -> Result<(String, String)> {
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
            (Some(n), Some(e)) => Ok((n, e)),
            _ => bail!("config not found"),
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
