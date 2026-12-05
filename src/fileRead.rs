use crate::config::{META_SIZE, Value};
use crate::decoder::decode;
use crate::error::SimpleDBErr;
use crate::file_handle::{FileLock, PathKind, isExist};
use std::fs::{File, metadata, read};
use std::io::{Read, Seek, SeekFrom};

pub fn getMeta(path: &str) -> Result<Vec<(u8, usize)>, SimpleDBErr> {
    let _lock = FileLock::shared(path)?;
    let metaPath = format!("{path}.met");
    let meta = metadata(&metaPath).map_err(|e| SimpleDBErr::NotFound(e.to_string()))?;
    if !meta.is_file() {
        return Err(SimpleDBErr::InvalidFileType(format!("meta is not a file: {metaPath}")));
    }

    let byt = read(&metaPath).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    if byt.len() % META_SIZE != 0 {
        return Err(SimpleDBErr::InvalidMeta(format!("invalid meta size: {}", byt.len())));
    }

    let mut metaInfo: Vec<(u8, usize)> = Vec::new();
    for chunk in byt.chunks(META_SIZE) {
        let t = chunk[0];
        let s = usize::from_le_bytes(chunk[1..].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
        metaInfo.push((t, s));
    }
    Ok(metaInfo)
}

pub fn readRaw(path: &str, s: usize, e: usize) -> Result<Vec<u8>, SimpleDBErr> {
    let _lock = FileLock::shared(path)?;
    if e < s {
        return Err(SimpleDBErr::InvalidRange { s, e });
    }

    let mut field = File::open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    field.seek(SeekFrom::Start(s as u64)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let mut buffer = Vec::new();
    field.take((e - s) as u64).read_to_end(&mut buffer).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(buffer)
}

pub fn readIdx(path: &str, index: usize) -> Result<Value, SimpleDBErr> {
    match isExist(path)? {
        PathKind::File => {}
        PathKind::Dir => return Err(SimpleDBErr::InvalidFileType(format!("cannot read from dir: {path}"))),
    }

    let metaPath = format!("{path}.met");
    let s = index * META_SIZE;
    let meta = readRaw(&metaPath, s, s + META_SIZE)?;
    let t = meta[0];
    let offset = usize::from_le_bytes(meta[1..META_SIZE].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
    decode(path, t, offset)
}
