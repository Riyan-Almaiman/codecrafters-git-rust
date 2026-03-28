use std::{env, path::PathBuf};

pub struct Repository {
  pub  directory: PathBuf,
   pub objects_path: PathBuf,
   pub refs_path: PathBuf,
   pub head_file: PathBuf,
   pub  is_initialized: bool
}
impl Repository {
    pub fn init() -> Self {
        let current_dir = env::current_dir().unwrap().join(".git");
        let mut repo =Repository {
            directory: current_dir.clone(),
            objects_path: current_dir.clone().join("objects"),
            refs_path: current_dir.clone().join("refs"),
            head_file: current_dir.clone().join("HEAD"),
            is_initialized: false
        };
        repo.is_initialized();
        repo
    }

    pub fn is_initialized(&mut self) -> bool {
            let mut is_initialized = false;

        if self.directory.exists() && self.head_file.exists() && self.refs_path.exists() && self.objects_path.exists() {
            is_initialized =true 
        }
        self.is_initialized = is_initialized;
        is_initialized
    }
   
}
