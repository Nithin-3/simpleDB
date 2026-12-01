use crate::file_state::FileState;
use std::{fs, os::unix::fs::MetadataExt};

const MAGIC: &[u8; 8] = &[0xFF, 3, 0x80, 0xFE, 0, 0xFA, 0, 0];
const MIN_FILE_LEN: usize = 8;

pub fn read(fileName: &str) -> FileState {
    match fs::read(fileName) {
        Ok(bytes) => {
            if bytes.len() < MIN_FILE_LEN {
                return FileState::Error("file too short: need at least 8 bytes".to_string());
            }
            if &bytes[0..8] != MAGIC {
                return FileState::Unknown;
            }
            FileState::Success(bytes)
        }
        Err(e) => FileState::Error(e.to_string()),
    }
}

pub fn write(fileName: &str, data: &[u8]) -> FileState {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(data);
    match fs::write(fileName, out) {
        Ok(()) => FileState::Closed,
        Err(e) => FileState::Error(e.to_string()),
    }
}

pub fn check(path: &str) {
    let meta = fs::metadata(path).expect("path is not exist : {path}");
    match meta.file_type() {
        t if t.is_file() => println!("Regular file"),
        t if t.is_dir() => println!("Directory"),
        t if t.is_symlink() => println!("Symbolic link"),
        _ => println!("Unknown file type"),
    }
}
