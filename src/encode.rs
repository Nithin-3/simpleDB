use crate::config::*;
use crate::error::SimpleDBErr;
use std::fs::{OpenOptions, metadata};
use std::io::{Read, Seek, SeekFrom, Write};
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

fn getMeta(data: &Value) -> u8 {
    match data {
        Value::Bool(_) => META_BOOL,
        Value::U8(_) => META_U8,
        Value::U16(_) => META_U16,
        Value::U32(_) => META_U32,
        Value::U64(_) => META_U64,
        Value::U128(_) => META_U128,
        Value::I8(_) => META_I8,
        Value::I16(_) => META_I16,
        Value::I32(_) => META_I32,
        Value::I64(_) => META_I64,
        Value::I128(_) => META_I128,
        Value::F32(_) => META_F32,
        Value::F64(_) => META_F64,
        Value::String(_) => META_STRING,
        Value::List(_) => META_LIST,
    }
}

fn getData(data: Value) -> Vec<u8> {
    match data {
        Value::Bool(v) => vec![v as u8],
        Value::U8(v) => vec![v],
        Value::U16(v) => v.to_le_bytes().to_vec(),
        Value::U32(v) => v.to_le_bytes().to_vec(),
        Value::U64(v) => v.to_le_bytes().to_vec(),
        Value::U128(v) => v.to_le_bytes().to_vec(),
        Value::I8(v) => vec![v as u8],
        Value::I16(v) => v.to_le_bytes().to_vec(),
        Value::I32(v) => v.to_le_bytes().to_vec(),
        Value::I64(v) => v.to_le_bytes().to_vec(),
        Value::I128(v) => v.to_le_bytes().to_vec(),
        Value::F32(v) => v.to_le_bytes().to_vec(),
        Value::F64(v) => v.to_le_bytes().to_vec(),
        Value::String(v) => {
            let bytes = v.as_bytes();
            let mut out = Vec::new();
            out.extend_from_slice(&(bytes.len()).to_le_bytes());
            out.extend_from_slice(bytes);
            out
        }
        Value::List(items) => {
            let mut inner = Vec::new();
            let mut c: usize = 0;
            for item in items {
                inner.push(getMeta(&item));
                inner.extend(getData(item));
                c += 1;
            }
            let mut out = Vec::new();
            out.extend_from_slice(&c.to_le_bytes());
            out.extend_from_slice(&inner);
            out
        }
    }
}

#[derive(Debug)]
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
