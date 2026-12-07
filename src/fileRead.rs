use crate::config::{META_SIZE, Value};
use crate::decoder::decode;
use crate::error::SimpleDBErr;
use crate::file_handle::{FileLock, PathKind, isExist};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

pub fn readRaw(path: &str, s: usize, e: usize, _lock: &FileLock) -> Result<Vec<u8>, SimpleDBErr> {
    if e < s {
        return Err(SimpleDBErr::InvalidRange { s, e });
    }

    let mut field = File::open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    field.seek(SeekFrom::Start(s as u64)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let mut buffer = Vec::new();
    field.take((e - s) as u64).read_to_end(&mut buffer).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(buffer)
}

pub fn readIdx(path: &str, index: usize, lock: &FileLock) -> Result<Value, SimpleDBErr> {
    match isExist(path)? {
        PathKind::File => {}
        PathKind::Dir => return Err(SimpleDBErr::InvalidFileType(format!("cannot read from dir: {path}"))),
    }

    let metaPath = format!("{path}.met");
    let s = index * META_SIZE;
    let meta = readRaw(&metaPath, s, s + META_SIZE, lock)?;
    if meta.is_empty() {
        return Err(SimpleDBErr::InvalidLength { len: 0, ctx: "end reached" });
    }
    let t = meta[0];
    let offset = usize::from_le_bytes(meta[1..META_SIZE].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
    decode(path, t, offset, lock)
}
