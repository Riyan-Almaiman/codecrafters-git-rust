use std::{env, fs::File, io::Read, path::PathBuf};

use anyhow::{Result, bail};
use flate2::read::ZlibDecoder;

pub struct BlobObject {
    contents: String,
    size: u64,
}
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
        let mut repo = Repository {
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

    pub fn read_object_from_hash(&mut self, hash: &str) -> Result<String> {
        let object_path = self.get_object_path_from_hash(hash)?;

        let mut contents = String::new();
        let file = File::open(object_path)?;
        let mut zlib: ZlibDecoder<File> = ZlibDecoder::new(file);
        let mut buf = [0u8; 1];
        loop {
            let n = zlib.read(&mut buf)?;
            if n == 0 {
                break;
            }
            if buf[0] == 0 {
                break;
            }
        }
        zlib.read_to_string(&mut contents)?;
        
        Ok(contents.trim().to_owned())
    }

    pub fn get_object_path_from_hash(&mut self, hash: &str) -> Result<PathBuf> {
        if !self.is_initialized {
            bail!("No repo found")
        }
        let object_path = self.objects_path.join(&hash[0..2]).join(&hash[2..]);
        if !object_path.exists() {
            bail!("Object not found");
        }
        Ok(object_path)
    }
}
