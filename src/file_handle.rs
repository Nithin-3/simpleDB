use crate::config::Value;
use crate::decoder::decode;
use crate::error::SimpleDBErr;
use std::fs::{metadata, read, read_dir, read_link, symlink_metadata};
use std::mem::size_of;

const META_CHUNK_SIZE: usize = size_of::<u8>() + size_of::<usize>();

fn getMeta(path: &str) -> Result<Vec<(u8, usize)>, SimpleDBErr> {
    let meta_path = format!("{path}.met");
    let meta = metadata(&meta_path).map_err(|e| SimpleDBErr::NotFound(e.to_string()))?;
    if !meta.is_file() {
        return Err(SimpleDBErr::InvalidFileType(format!("meta is not a file: {meta_path}")));
    }

    let byt = read(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    if byt.len() % META_CHUNK_SIZE != 0 {
        return Err(SimpleDBErr::InvalidMeta(format!("invalid meta size: {}", byt.len())));
    }

    let mut meta_info: Vec<(u8, usize)> = Vec::new();
    for chunk in byt.chunks(META_CHUNK_SIZE) {
        let t = chunk[0];
        let s = usize::from_le_bytes(chunk[1..].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
        meta_info.push((t, s));
    }
    Ok(meta_info)
}

pub fn travel(path: &str) -> Result<(), SimpleDBErr> {
    let field_meta = symlink_metadata(path).map_err(|e| SimpleDBErr::Io(format!("{path}: {e}")))?;

    if field_meta.is_symlink() {
        print!("\nsymlink -> {}\n", path);
        let target = read_link(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        let target = if target.is_relative() { std::path::Path::new(path).parent().unwrap_or_else(|| std::path::Path::new("")).join(target) } else { target };
        let target = target.to_str().ok_or_else(|| SimpleDBErr::Io("invalid path".to_string()))?;
        travel(target)?;
    } else if field_meta.is_file() {
        print!("\nfile -> {}\n", path);
        let met = getMeta(path)?;
        for (t, s) in met {
            let val = decode(path, t, s)?;
            match &val {
                Value::List(items) => {
                    print!("[");
                    for (i, item) in items.iter().enumerate() {
                        if i > 0 {
                            print!(", ");
                        }
                        print!("{:?}", item); // or recursively format
                    }
                    println!("]");
                }
                other => println!("{:?}", other),
            }
        }
    } else if field_meta.is_dir() {
        print!("\ndir -> {}\n", path);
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
