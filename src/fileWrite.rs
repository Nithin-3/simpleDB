use crate::config::{META_SIZE, Value};
use crate::decoder::{decode, payloadLen};
use crate::encode::{getData, getMeta};
use crate::error::SimpleDBErr;
use crate::file_handle::{FileLock, PathKind, isExist};
use crate::fileRead::readRaw;
use std::fs::{OpenOptions, metadata, read};
use std::io::{Read, Seek, SeekFrom, Write};

const CHUNK_SIZE: usize = 8192;
fn insertFile(path: &str, data: &[u8], offset: u64) -> Result<(), SimpleDBErr> {
    let mut file = OpenOptions::new().read(true).write(true).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let fileSize = file.metadata().map_err(|e| SimpleDBErr::Io(e.to_string()))?.len();

    if offset > fileSize {
        return Err(SimpleDBErr::InvalidRange { s: offset as usize, e: fileSize as usize });
    }

    let insertSize = data.len() as u64;

    if insertSize == 0 {
        return Ok(());
    }

    // Extend the file to make room
    file.set_len(fileSize + insertSize).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut remaining = fileSize - offset;

    // Move existing data backwards
    while remaining > 0 {
        let chunkSize = remaining.min(CHUNK_SIZE as u64) as usize;
        let src = offset + remaining - chunkSize as u64;
        let dst = src + insertSize;

        file.seek(SeekFrom::Start(src)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.read_exact(&mut buffer[..chunkSize]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        file.seek(SeekFrom::Start(dst)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.write_all(&buffer[..chunkSize]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        remaining -= chunkSize as u64;
    }

    // Write inserted data
    file.seek(SeekFrom::Start(offset)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    file.write_all(data).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(())
}

fn fixMeta(meta: &[u8], s: usize, delSize: usize) -> Result<Vec<u8>, SimpleDBErr> {
    if meta.len() < META_SIZE {
        return Ok(Vec::new());
    }

    let mut offset = usize::from_le_bytes(meta[1..META_SIZE].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta offset".to_string()))?);
    if offset > s {
        offset -= delSize;
    } else if offset == s {
        return fixMeta(&meta[META_SIZE..], s, delSize);
    }

    let mut out = Vec::with_capacity(meta.len());
    out.push(meta[0]);
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&fixMeta(&meta[META_SIZE..], s, delSize)?);
    Ok(out)
}

fn delfile(path: &str, s: u64, e: u64) -> Result<u64, SimpleDBErr> {
    let mut file = OpenOptions::new().read(true).write(true).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let fileSize = file.metadata().map_err(|e| SimpleDBErr::Io(e.to_string()))?.len();
    let e = e.min(fileSize);

    if e < s {
        return Err(SimpleDBErr::InvalidRange { s: s as usize, e: e as usize });
    }

    let deleteSize = e - s;
    if deleteSize == 0 {
        return Ok(deleteSize);
    }

    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut pos = e;

    // Move tail forward (left) into the deleted gap.
    while pos < fileSize {
        let chunkSize = ((fileSize - pos).min(CHUNK_SIZE as u64)) as usize;

        file.seek(SeekFrom::Start(pos)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.read_exact(&mut buffer[..chunkSize]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        file.seek(SeekFrom::Start(pos - deleteSize)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.write_all(&buffer[..chunkSize]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        pos += chunkSize as u64;
    }

    file.set_len(fileSize - deleteSize).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    Ok(deleteSize)
}

pub fn append(path: &str, data: &Value, index: isize) -> Result<(), SimpleDBErr> {
    let _lock = FileLock::exclusive(path)?;
    match isExist(path)? {
        PathKind::File => {}
        PathKind::Dir => return Err(SimpleDBErr::InvalidFileType(format!("cannot append to dir: {path}"))),
    }

    let metaPath = &format!("{path}.met");
    let metaLen = metadata(metaPath).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;

    let t = getMeta(data);
    let s = metadata(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;
    let raw = getData(data.clone());

    let mut file = OpenOptions::new().append(true).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    file.write_all(&raw).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let maxInd = metaLen / META_SIZE;

    let index: usize = if index < 0 {
        let i = maxInd as isize + 1 + index; // -1 => count (append at end)
        if i < 0 { 0usize } else { i as usize }
    } else {
        (index as usize).min(maxInd)
    };

    let mut metaBytes = vec![t];
    metaBytes.extend_from_slice(&s.to_le_bytes());

    insertFile(metaPath, &metaBytes, (index * META_SIZE) as u64)?;

    Ok(())
}

pub fn delField(path: &str, index: isize) -> Result<Value, SimpleDBErr> {
    let _lock = FileLock::exclusive(path)?;
    match isExist(path)? {
        PathKind::File => {}
        PathKind::Dir => return Err(SimpleDBErr::InvalidFileType(format!("cannot delete from dir: {path}"))),
    }

    let metaPath = format!("{path}.met");
    let metaLen = metadata(&metaPath).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;
    let maxInd = metaLen / META_SIZE;
    if maxInd == 0 {
        return Err(SimpleDBErr::InvalidRange { s: 0, e: 0 });
    }

    let index: usize = if index < 0 {
        let i = maxInd as isize + index; // -1 => last element
        if i < 0 { 0usize } else { i as usize }
    } else {
        (index as usize).min(maxInd - 1)
    };

    let s = index * META_SIZE;
    let meta = readRaw(&metaPath, s, s + META_SIZE)?;
    let t = meta[0];
    let s = usize::from_le_bytes(meta[1..META_SIZE].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
    let data = decode(path, t, s)?;
    let delSize = payloadLen(&data);

    delfile(path, s as u64, (s + delSize) as u64)?;

    let metaBytes = read(&metaPath).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    let newMeta = fixMeta(&metaBytes, s, delSize)?;
    let mut metaFile = OpenOptions::new().write(true).truncate(true).open(&metaPath).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    metaFile.write_all(&newMeta).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(data)
}

pub fn updateField(path: &str, data: &Value, index: isize) -> Result<Value, SimpleDBErr> {
    let val = delField(path, index)?;
    append(path, data, index)?;
    Ok(val)
}

// #[warn(dead_code, unused_variables, unknown_lints)]
// fn addInList(path: &str, data: &Value, lstInd: usize, valInd: isize) -> Result<(), SimpleDBErr> {
//     let metaPath = &format!("{path}.met");
//     let _lock = FileLock::exclusive(path)?;
//     let _lockmeta = FileLock::exclusive(metaPath)?;
//     match isExist(path)? {
//         PathKind::File => {}
//         PathKind::Dir => return Err(SimpleDBErr::InvalidFileType(format!("cannot append to dir: {path}"))),
//     }
//
//     let metaLen = metadata(metaPath).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;
//
//     let t = getMeta(data);
//     let lstInd = lstInd.min(metaLen / META_SIZE);
//     let meta = readRaw(metaPath, META_SIZE * lstInd, META_SIZE * (lstInd + 1))?;
//
//     if meta[0] != META_LIST {
//         return Err(SimpleDBErr::InvalidMeta("invalid index list not found".to_string()));
//     }
//     let offset = usize::from_le_bytes(meta[1..].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta offset".to_string()))?);
//     let list = decode(path, meta[0], offset)?;
//
//     let maxInd = match &list {
//         Value::List(items) => items.len(),
//         _ => return Err(SimpleDBErr::InvalidMeta("invalid index list not found".to_string())),
//     };
//
//     let valInd: usize = if valInd < 0 {
//         let i = maxInd as isize + 1 + valInd; // -1 => append at end
//         if i < 0 { 0usize } else { i as usize }
//     } else {
//         (valInd as usize).min(maxInd)
//     };
//
//     Ok(())
// }
