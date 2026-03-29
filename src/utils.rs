use std::{fs::File, io::{BufWriter, Write}, path::PathBuf};

use anyhow::Result;
use flate2::{Compression, write::ZlibEncoder};

      pub fn write_compressed_file( path: &PathBuf, contents: &[u8]) -> Result<()> {

        let file = BufWriter::new(File::create(path)?);
        let mut zlib = ZlibEncoder::new(file, Compression::default());
        zlib.write_all(contents)?;
        zlib.finish()?;

        Ok(())
    }