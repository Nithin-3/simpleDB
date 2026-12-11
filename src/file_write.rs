use crate::config::{META_SIZE, Value};
use crate::decoder::{decode, payload_len};
use crate::encode::{get_data, get_meta};
use crate::error::SimpleDBErr;
use crate::file_handle::{FileLock, PathKind, ensure_path};
use crate::file_read::read_raw;
use std::fs::{OpenOptions, metadata, read};
use std::io::{Read, Seek, SeekFrom, Write};

const CHUNK_SIZE: usize = 8192;

fn insert_file(path: &str, data: &[u8], offset: u64) -> Result<(), SimpleDBErr> {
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

fn fix_meta(meta: &[u8], s: usize, del_size: usize) -> Result<Vec<u8>, SimpleDBErr> {
    if meta.len() < META_SIZE {
        return Ok(Vec::new());
    }

    let mut offset = usize::from_le_bytes(meta[1..META_SIZE].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta offset".to_string()))?);
    if offset > s {
        offset -= del_size;
    } else if offset == s {
        return fix_meta(&meta[META_SIZE..], s, del_size);
    }

    let mut out = Vec::with_capacity(meta.len());
    out.push(meta[0]);
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&fix_meta(&meta[META_SIZE..], s, del_size)?);
    Ok(out)
}

fn delete_range(path: &str, s: u64, e: u64) -> Result<u64, SimpleDBErr> {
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

pub fn append(path: &str, data: &Value, index: isize) -> Result<(), SimpleDBErr> {
    let _lock = FileLock::exclusive(path)?;
    match ensure_path(path)? {
        PathKind::File => {}
        PathKind::Dir => {
            return Err(SimpleDBErr::InvalidFileType(format!("cannot append to dir: {path}")));
        }
    }

    let meta_path = &format!("{path}.met");
    let meta_len = metadata(meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;

    let t = get_meta(data);
    let s = metadata(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;
    let raw = get_data(data.clone());

    let mut file = OpenOptions::new().append(true).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    file.write_all(&raw).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    let max_index = meta_len / META_SIZE;

    let index: usize = if index < 0 {
        let i = max_index as isize + 1 + index; // -1 => count (append at end)
        if i < 0 { 0usize } else { i as usize }
    } else {
        (index as usize).min(max_index)
    };

    let mut meta_bytes = vec![t];
    meta_bytes.extend_from_slice(&s.to_le_bytes());

    insert_file(meta_path, &meta_bytes, (index * META_SIZE) as u64)?;

    Ok(())
}

pub fn delete_field(path: &str, index: Option<isize>) -> Result<Option<Value>, SimpleDBErr> {
    let _lock = FileLock::exclusive(path)?;
    let meta_path = format!("{path}.met"); // TODO: delete .lok
    if !std::path::Path::new(path).exists() {
        if index.is_some() {
            return Err(SimpleDBErr::NotFound(format!("field not found: {path}")));
        }
        return Ok(None);
    }

    let field_meta = std::fs::symlink_metadata(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    if field_meta.is_dir() {
        if index.is_some() {
            return Err(SimpleDBErr::InvalidFileType(format!("cannot delete index from dir: {path}")));
        }
        std::fs::remove_dir_all(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        let _ = std::fs::remove_file(&meta_path);
        return Ok(None);
    }

    if !field_meta.is_file() {
        return Err(SimpleDBErr::InvalidFileType(format!("unknown path type: {path}")));
    }

    let Some(index) = index else {
        std::fs::remove_file(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        if std::path::Path::new(&meta_path).exists() {
            std::fs::remove_file(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        }
        return Ok(None);
    };

    let meta_len = metadata(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?.len() as usize;
    let max_index = meta_len / META_SIZE;
    if max_index == 0 {
        return Err(SimpleDBErr::InvalidRange { s: 0, e: 0 });
    }

    let index: usize = if index < 0 {
        let i = max_index as isize + index; // -1 => last element
        if i < 0 { 0usize } else { i as usize }
    } else {
        (index as usize).min(max_index - 1)
    };

    let s = index * META_SIZE;
    let meta = read_raw(&meta_path, s, s + META_SIZE, &_lock)?;
    let t = meta[0];
    let s = usize::from_le_bytes(meta[1..META_SIZE].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
    let data = decode(path, t, s, &_lock)?;
    let delete_size = payload_len(&data);

    delete_range(path, s as u64, (s + delete_size) as u64)?;

    let meta_bytes = read(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    let new_meta = fix_meta(&meta_bytes, s, delete_size)?;
    let mut meta_file = OpenOptions::new().write(true).truncate(true).open(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    meta_file.write_all(&new_meta).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(Some(data))
}

pub fn update_field(path: &str, data: &Value, index: isize) -> Result<Value, SimpleDBErr> {
    let val = delete_field(path, Some(index))?.ok_or_else(|| SimpleDBErr::NotFound(format!("field not found: {path}")))?;
    append(path, data, index)?;
    Ok(val)
}

pub fn connect(path: &str, link_to: &str) -> Result<(), SimpleDBErr> {
    if let Some(parent) = std::path::Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    }
    std::os::unix::fs::symlink(link_to, path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    Ok(())
}
