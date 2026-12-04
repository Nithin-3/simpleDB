use crate::config::Value;
// use crate::decoder::decode;
use crate::encode::{getData, getMeta};
use crate::error::SimpleDBErr;
use crate::file_handle::FileLock;
// use crate::fileRead::readRaw;
use std::fs::{OpenOptions, metadata};
use std::io::{Read, Seek, SeekFrom, Write};
use std::mem::size_of;
use std::path::Path;

const CHUNK_SIZE: usize = 8192;
fn insertFile(path: &str, data: &[u8], offset: u64) -> Result<(), SimpleDBErr> {
    let mut file = OpenOptions::new().read(true).write(true).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let file_size = file.metadata().map_err(|e| SimpleDBErr::Io(e.to_string()))?.len();

    if offset > file_size {
        return Err(SimpleDBErr::InvalidRange { s: offset as usize, e: file_size as usize });
    }

    let insert_size = data.len() as u64;

    if insert_size == 0 {
        return Ok(());
    }

    // Extend the file to make room
    file.set_len(file_size + insert_size).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut remaining = file_size - offset;

    // Move existing data backwards
    while remaining > 0 {
        let chunk_size = remaining.min(CHUNK_SIZE as u64) as usize;
        let src = offset + remaining - chunk_size as u64;
        let dst = src + insert_size;

        file.seek(SeekFrom::Start(src)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.read_exact(&mut buffer[..chunk_size]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        file.seek(SeekFrom::Start(dst)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.write_all(&buffer[..chunk_size]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        remaining -= chunk_size as u64;
    }

    // Write inserted data
    file.seek(SeekFrom::Start(offset)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    file.write_all(data).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(())
}

fn delMeta(meta: &[u8], s: usize, delSize: usize) -> Result<Vec<u8>, SimpleDBErr> {
    if meta.len() < META_SIZE {
        return Ok(Vec::new());
    }

    let mut offset = usize::from_le_bytes(meta[1..META_SIZE].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta offset".to_string()))?);
    if offset > s {
        offset -= delSize;
    }

    let mut out = Vec::with_capacity(meta.len());
    out.push(meta[0]);
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&delMeta(&meta[META_SIZE..], s, delSize)?);
    Ok(out)
}

fn delfile(path: &str, s: u64, e: u64) -> Result<u64, SimpleDBErr> {
    let mut file = OpenOptions::new().read(true).write(true).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let file_size = file.metadata().map_err(|e| SimpleDBErr::Io(e.to_string()))?.len();
    let e = e.min(file_size);

    if e < s {
        return Err(SimpleDBErr::InvalidRange { s: s as usize, e: e as usize });
    }

    let delete_size = e - s;
    if delete_size == 0 {
        return Ok(delete_size);
    }

    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut pos = e;

    // Move tail forward (left) into the deleted gap.
    while pos < file_size {
        let chunk_size = ((file_size - pos).min(CHUNK_SIZE as u64)) as usize;

        file.seek(SeekFrom::Start(pos)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.read_exact(&mut buffer[..chunk_size]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        file.seek(SeekFrom::Start(pos - delete_size)).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.write_all(&buffer[..chunk_size]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

        pos += chunk_size as u64;
    }

    file.set_len(file_size - delete_size).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    Ok(delete_size)
}

pub enum PathKind {
    File,
    Dir,
}

fn isExist(path: &str) -> Result<PathKind, SimpleDBErr> {
    let p = Path::new(path);
    let meta_path = format!("{path}.met");
    let mp = Path::new(&meta_path);

    if p.exists() {
        if p.is_dir() {
            return Ok(PathKind::Dir);
        }
        if p.is_file() {
            if !mp.exists() {
                OpenOptions::new().create(true).write(true).truncate(false).open(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
            }
            return Ok(PathKind::File);
        }
        return Err(SimpleDBErr::InvalidFileType(format!("unknown path type: {path}")));
    }

    if let Some(parent) = p.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    }
    OpenOptions::new().create(true).write(true).truncate(false).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    OpenOptions::new().create(true).write(true).truncate(false).open(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(PathKind::File)
}

const META_SIZE: usize = size_of::<u8>() + size_of::<usize>();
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

    let mut meta_bytes = vec![t];
    meta_bytes.extend_from_slice(&s.to_le_bytes());

    insertFile(metaPath, &meta_bytes, (index * META_SIZE) as u64)?;

    Ok(())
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
