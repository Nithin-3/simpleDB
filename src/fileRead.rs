use crate::error::SimpleDBErr;
use std::fs::{metadata, read, File};
use std::io::{Read, Seek, SeekFrom};
use std::mem::size_of;

const META_CHUNK_SIZE: usize = size_of::<u8>() + size_of::<usize>();

pub fn getMeta(path: &str) -> Result<Vec<(u8, usize)>, SimpleDBErr> {
    // TODO: lock file path.lok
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
    // TODO: unlock file path.lok
    Ok(meta_info)
}

pub fn readRaw(path: &str, s: usize, e: usize) -> Result<Vec<u8>, SimpleDBErr> {
    // TODO: lock file path.lok
    if e < s {
        return Err(SimpleDBErr::InvalidRange { s, e });
    }

    let mut field = File::open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    field.seek(SeekFrom::Start(s as u64)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let mut buffer = Vec::new();
    field.take((e - s) as u64).read_to_end(&mut buffer).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    // TODO: unlock file path.lok
    Ok(buffer)
}
