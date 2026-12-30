pub mod bencode;
pub mod errors;
pub mod metainfo;
pub mod models;
pub mod network;

use std::io;
use std::{fs, path::Path};

/// File to check if provided input is a file through metadata check
pub fn is_file(path: &Path) -> io::Result<bool> {
    Ok(fs::metadata(path)?.is_file())
}
