use crate::config::Value;
use crate::decoder::decode;
use crate::error::SimpleDBErr;
use crate::file_state::FileState;
use std::fs::{File, metadata, read, read_dir, read_link, symlink_metadata};
use std::io::{Read, Seek, SeekFrom};
use std::mem::size_of;

const MAGIC: &[u8; 8] = &[0xFF, 3, 0x80, 0xFE, 0, 0xFA, 0, 0];
const MIN_FILE_LEN: usize = 8;

const META_CHUNK_SIZE: usize = 2 * size_of::<usize>() + size_of::<u8>();

fn getMeta(path: &str) -> Result<Vec<(usize, usize, u8)>, SimpleDBErr> {
    let meta_path = format!("{path}.met");
    let meta = metadata(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    if !meta.is_file() {
        return Err(SimpleDBErr::InvalidFileType(format!("meta is not a file: {meta_path}")));
    }

    let byt = read(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    if byt.len() % META_CHUNK_SIZE != 0 {
        return Err(SimpleDBErr::InvalidMeta(format!("invalid meta size: {}", byt.len())));
    }

    let mut metaInfo: Vec<(usize, usize, u8)> = Vec::new();
    for chunk in byt.chunks(META_CHUNK_SIZE) {
        let split = size_of::<usize>();
        let end = 2 * size_of::<usize>();

        let s = usize::from_le_bytes(chunk[0..split].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
        let e = usize::from_le_bytes(chunk[split..end].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
        let t = chunk[end];
        metaInfo.push((s, e, t));
    }
    Ok(metaInfo)
}

fn readRaw(path: &str, s: usize, e: usize) -> Result<Vec<u8>, SimpleDBErr> {
    if e < s {
        return Err(SimpleDBErr::InvalidRange { s, e });
    }

    let mut field = File::open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    field.seek(SeekFrom::Start(s as u64)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let mut buffer = Vec::new();
    field.take((e - s) as u64).read_to_end(&mut buffer).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(buffer)
}

pub fn travel(path: &str) -> Result<(), SimpleDBErr> {
    let fieldMeta = symlink_metadata(path).map_err(|e| SimpleDBErr::Io(format!("{path}: {e}")))?;

    if fieldMeta.is_symlink() {
        let target = read_link(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        let target = if target.is_relative() { std::path::Path::new(path).parent().unwrap_or_else(|| std::path::Path::new("")).join(target) } else { target };
        let target = target.to_str().ok_or_else(|| SimpleDBErr::Io("invalid path".to_string()))?;
        travel(target)?;
    } else if fieldMeta.is_file() {
        let met = getMeta(path)?;
        for (s, e, t) in met {
            let raw = readRaw(path, s, e)?;
            let mut data = vec![t];
            data.extend_from_slice(&raw);
            let val = decode(&data)?;
            println!("\nstart {}, end {}, type {}", s, e, t);
            println!("{:?}", val);
        }
    } else if fieldMeta.is_dir() {
        let entries = read_dir(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        for entry in entries {
            let entry = entry.map_err(|e| SimpleDBErr::Io(e.to_string()))?;
            let name = entry.file_name();
            if name == "." || name == ".." {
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
