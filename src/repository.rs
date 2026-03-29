use std::{
    env,
    fs::{self, File},
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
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
            if name.starts_with('.'){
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
        tree.sort_by(|a: &TreeEntry, b| a.name.cmp(&b.name));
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
            "tree" => b"tree ",
            "blob" => b"blob ",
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
}
