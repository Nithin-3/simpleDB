use crate::decoder::decode;
use crate::error::SimpleDBErr;
use crate::fileRead::getMeta;
use std::fs::{read_dir, read_link, symlink_metadata};

pub fn travel(path: &str) -> Result<(), SimpleDBErr> {
    let field_meta = symlink_metadata(path).map_err(|e| SimpleDBErr::Io(format!("{path}: {e}")))?;

    if field_meta.is_symlink() {
        print!("\nsymlink -> {}", path);
        let target = read_link(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        let target = if target.is_relative() { std::path::Path::new(path).parent().unwrap_or_else(|| std::path::Path::new("")).join(target) } else { target };
        let target = target.to_str().ok_or_else(|| SimpleDBErr::Io("invalid path".to_string()))?;
        travel(target)?;
    } else if field_meta.is_file() {
        print!("\nfile -> {}", path);
        let met = getMeta(path)?;
        for (t, s) in met {
            let val = decode(path, t, s)?;
            print!("\n{:?}", val);
        }
    } else if field_meta.is_dir() {
        print!("\ndir -> {}", path);
        let entries = read_dir(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        for entry in entries {
            let entry = entry.map_err(|e| SimpleDBErr::Io(e.to_string()))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == "." || name == ".." || name.ends_with(".met") {
                continue;
            }
            let child = entry.path();
            let child = child.to_str().ok_or_else(|| SimpleDBErr::Io("invalid path".to_string()))?;
            travel(child)?;
        }
    } else {
        return Err(SimpleDBErr::InvalidFileType(format!("unknown file type: {path}")));
    }

    Ok(())
}
