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
            for item in items {
                inner.push(getMeta(&item));
                inner.extend(getData(item));
            }
            let mut out = Vec::new();
            out.extend_from_slice(&(inner.len()).to_le_bytes());
            out.extend_from_slice(&inner);
            out
        }
    }
}

pub fn append(path: &str, data: &Value) -> Result<(), SimpleDBErr> {
    if !Path::new(path).exists() || !Path::new(&format!("{path}.met")).exists() {
        return Err(SimpleDBErr::NotFound("field not found".to_string()));
    }

    let t = getMeta(data);
    let s = metadata(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;
    let raw = getData(data.clone());

    let mut file = OpenOptions::new().append(true).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    file.write_all(&raw).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let mut meta_file = OpenOptions::new().append(true).open(format!("{path}.met")).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    meta_file.write_all(&[t]).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    meta_file.write_all(&s.to_le_bytes()).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(())
}
