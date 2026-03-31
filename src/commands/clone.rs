use std::{env, path::PathBuf};

use anyhow::Result;

use crate::{
    network::{extract_head_hash, fetch_pack},
    packfile::PackFile,
    repository::{ObjectType, Repository},
};
pub struct Clone {}
impl Clone {
    pub fn clone(url: &str, directory: Option<&str>) -> Result<()> {
        let url = url.trim_end_matches('/');
        let path = if let Some(dir) = directory {
            PathBuf::from(dir)
        } else {
            env::current_dir()?
        };
        std::fs::create_dir_all(&path)?;

        let mut repo = Repository::new(&path);
        repo.init()?;
        println!("{:?}", repo);
        let refs = reqwest::blocking::get(format!("{}/info/refs?service=git-upload-pack", url))?
            .bytes()?;

        let head_hash = extract_head_hash(&refs)?;

        let pack = fetch_pack(url, &head_hash)?;

        println!("{:?}", &pack[..20]);
        println!("{:?}", str::from_utf8(&pack[..20]));

        let pack_start = pack.windows(4).position(|w| w == b"PACK").unwrap();

        let pack = pack[pack_start..].to_vec();

        println!("pack length {}", pack.len());

        let packfile = PackFile::new(pack);

        let objects = packfile.parse_full_objects(&repo)?;
        repo.write_fetched_objects(&objects)?;
        repo.update_head(&head_hash)?;

        let (obj_type, commit_data) = objects.get(&head_hash).expect("HEAD commit not found");
        if !matches!(obj_type, ObjectType::Commit) {
            panic!("HEAD is not a commit");
        }

        let commit_str = String::from_utf8_lossy(commit_data);

        let tree_hash = commit_str
            .lines()
            .find(|l| l.starts_with("tree "))
            .expect("no tree in commit")
            .split_whitespace()
            .nth(1)
            .unwrap();

        println!("looking for root tree {}", tree_hash);
        println!("exists? {}", objects.contains_key(tree_hash));
        repo.checkout_tree(tree_hash, &objects, &path)?;
        Ok(())
    }
}
