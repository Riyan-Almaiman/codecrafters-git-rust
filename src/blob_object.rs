use core::hash;
use std::fs::{self, DirEntry};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::path::PathBuf;
use std::{fs::File, io::Read};

use anyhow::{Result, bail};
use flate2::Compression;
use flate2::write::ZlibEncoder;
use is_executable::IsExecutable;

pub enum ObjectFile {
    Blob {
        hash: String,
        contents: String,
    },
    Tree {
        hash: String,
        entries: Vec<TreeEntry>,
    },
}
pub struct TreeEntry {
    pub mode: EntryMode,
    pub name: String,
    pub hash: String,
}

impl ObjectFile {
    pub fn entries_to_bytes(entries: &[TreeEntry]) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();

        for entry in entries {
            let mode_str = match &entry.mode {
                EntryMode::RegularFile(s) => s,
                EntryMode::ExecutableFile(s) => s,
                EntryMode::SymbolicLink(s) => s,
                EntryMode::Directory(s) => s,
            };

            bytes.extend_from_slice(mode_str.as_bytes());
            bytes.push(b' ');
            bytes.extend_from_slice(entry.name.as_bytes());
            bytes.push(b'\0');

            let binary_hash = hex::decode(&entry.hash)?;

            bytes.extend_from_slice(&binary_hash);
        }

        Ok(bytes)
    }
    pub fn read_object(hash: &str, contents: &[u8]) -> Result<ObjectFile> {
        let null_pos = contents.iter().position(|&b| b == b'\0').unwrap();

        let (object_type, size) = str::from_utf8(&contents[..null_pos])?
            .split_once(' ')
            .unwrap();
        let data = &contents[null_pos + 1..];

        let object = match object_type {
            "tree" => Self::Tree {
                hash: hash.to_string(),
                entries: Self::parse_tree(data)?,
            },
            "blob" => Self::Blob {
                hash: hash.to_string(),
                contents: str::from_utf8(data)?.to_string(),
            },
            _ => bail!("invalid blob"),
        };

        Ok(object)
    }

    fn parse_tree(contents: &[u8]) -> Result<Vec<TreeEntry>> {
        let mut entries = Vec::new();
        if contents.is_empty() {
            bail!("empty tree object")
        }
        let mut i = 0;
        while i < contents.len() {
            let null_pos = contents[i..].iter().position(|&b| b == b'\0').unwrap() + i;
            let (mode, name) = str::from_utf8(&contents[i..null_pos])?
                .split_once(' ')
                .unwrap();
            let hash_start = null_pos + 1;
            let hash_end = hash_start + 20;
            let hash_hex = hex::encode(&contents[hash_start..hash_end]);
            entries.push(TreeEntry {
                mode: EntryMode::get_mode(mode)?,
                name: name.to_string(),
                hash: hash_hex,
            });
            i = hash_end
        }

        Ok(entries)
    }
    pub fn format_tree(contents: &[u8]) -> Vec<u8> {
        let prefix = b"tree ";
        let null_byte: &[u8] = "\0".as_bytes();
        let blob = [
            prefix,
            contents.len().to_string().as_bytes(),
            null_byte,
            &contents,
        ]
        .concat();
        blob
    }
}

pub enum EntryMode {
    RegularFile(String),
    ExecutableFile(String),
    SymbolicLink(String),
    Directory(String),
}
impl EntryMode {
    pub fn get_mode(code: &str) -> Result<Self> {
        let mode = match code {
            "100644" => Self::RegularFile("100644".to_string()),
            "100755" => Self::ExecutableFile("100755".to_string()),
            "120000" => Self::SymbolicLink("120000".to_string()),
            "40000" => Self::Directory("40000".to_string()),
            _ => bail!("Invalid mode"),
        };

        Ok(mode)
    }
    pub fn get_mode_from_entry(entry: DirEntry) -> Result<Self> {
        if entry.path().is_executable() {
            return Ok(Self::get_mode("100755")?);
        }
        if entry.metadata()?.is_symlink() {
            return Ok(Self::get_mode("120000")?);
        }
        if entry.metadata()?.is_dir() {
            return Ok(Self::get_mode("40000")?);
        }
        if entry.metadata()?.is_file() {
            return Ok(Self::get_mode("100644")?);
        }

        bail!("invalid entry")
    }
}
