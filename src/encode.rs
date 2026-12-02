use crate::config::*;
use crate::error::SimpleDBErr;
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};

fn insertFile(path: &str, data: &[u8], offset: u64) -> Result<(), SimpleDBErr> {
    const CHUNK_SIZE: usize = 8192;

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

pub fn addMeta(data: Value) -> Vec<u8> {
    match data {
        Value::Bool(v) => vec![META_BOOL, v as u8],
        Value::U8(v) => vec![META_U8, v],
        Value::U16(v) => {
            let mut out = vec![META_U16];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::U32(v) => {
            let mut out = vec![META_U32];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::U64(v) => {
            let mut out = vec![META_U64];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::U128(v) => {
            let mut out = vec![META_U128];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::I8(v) => vec![META_I8, v as u8],
        Value::I16(v) => {
            let mut out = vec![META_I16];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::I32(v) => {
            let mut out = vec![META_I32];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::I64(v) => {
            let mut out = vec![META_I64];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::I128(v) => {
            let mut out = vec![META_I128];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::F32(v) => {
            let mut out = vec![META_F32];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::F64(v) => {
            let mut out = vec![META_F64];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
        Value::String(v) => {
            let bytes = v.as_bytes();
            let mut out = vec![META_STRING];
            out.extend_from_slice(&(bytes.len() as i32).to_le_bytes());
            out.extend_from_slice(bytes);
            out
        }
        Value::List(items) => {
            let mut inner = Vec::new();
            for item in items {
                inner.extend(addMeta(item));
            }
            let mut out = vec![META_LIST];
            out.extend_from_slice(&(inner.len() as usize).to_le_bytes());
            out.extend_from_slice(&inner);
            out
        }
    }
}
