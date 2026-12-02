use crate::config::*;
use crate::decoder::decode;
use crate::error::SimpleDBErr;
use std::fs::{File, metadata, read, read_dir, read_link, symlink_metadata};
use std::io::{Read, Seek, SeekFrom};
use std::mem::size_of;

// const MAGIC: &[u8; 8] = &[0xFF, 3, 0x80, 0xFE, 0, 0xFA, 0, 0];
// const MIN_FILE_LEN: usize = 8;

const META_CHUNK_SIZE: usize = size_of::<u8>() + size_of::<usize>();

fn getMeta(path: &str) -> Result<Vec<(u8, usize)>, SimpleDBErr> {
    let meta_path = format!("{path}.met");
    let meta = metadata(&meta_path).map_err(|e| SimpleDBErr::NotFound(e.to_string()))?;
    if !meta.is_file() {
        return Err(SimpleDBErr::InvalidFileType(format!("meta is not a file: {meta_path}")));
    }

    let byt = read(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    if byt.len() % META_CHUNK_SIZE != 0 {
        return Err(SimpleDBErr::InvalidMeta(format!("invalid meta size: {}", byt.len())));
    }

    let mut metaInfo: Vec<(u8, usize)> = Vec::new();
    for chunk in byt.chunks(META_CHUNK_SIZE) {
        let t = chunk[0];
        let s = usize::from_le_bytes(chunk[1..].try_into().map_err(|_| SimpleDBErr::InvalidMeta("invalid meta chunk".to_string()))?);
        metaInfo.push((t, s));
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

fn getData(path: &str, t: u8, s: usize) -> Result<Value, SimpleDBErr> {
    let val = match t {
        META_BOOL => {
            Value::Bool(readRaw(path, s, s + size_of::<u8>())?[0] != 0)
        }
        META_U8 => {
            Value::U8(readRaw(path, s, s + size_of::<u8>())?[0])
        }
        META_U16 => {
            let raw = readRaw(path, s, s + size_of::<u16>())?;
            let len = raw.len();
            Value::U16(u16::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u16" })?))
        }
        META_U32 => {
            let raw = readRaw(path, s, s + size_of::<u32>())?;
            let len = raw.len();
            Value::U32(u32::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u32" })?))
        }
        META_U64 => {
            let raw = readRaw(path, s, s + size_of::<u64>())?;
            let len = raw.len();
            Value::U64(u64::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u64" })?))
        }
        META_U128 => {
            let raw = readRaw(path, s, s + size_of::<u128>())?;
            let len = raw.len();
            Value::U128(u128::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u128" })?))
        }
        META_I8 => {
            Value::I8(readRaw(path, s, s + size_of::<i8>())?[0] as i8)
        }
        META_I16 => {
            let raw = readRaw(path, s, s + size_of::<i16>())?;
            let len = raw.len();
            Value::I16(i16::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i16" })?))
        }
        META_I32 => {
            let raw = readRaw(path, s, s + size_of::<i32>())?;
            let len = raw.len();
            Value::I32(i32::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i32" })?))
        }
        META_I64 => {
            let raw = readRaw(path, s, s + size_of::<i64>())?;
            let len = raw.len();
            Value::I64(i64::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i64" })?))
        }
        META_I128 => {
            let raw = readRaw(path, s, s + size_of::<i128>())?;
            let len = raw.len();
            Value::I128(i128::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i128" })?))
        }
        META_F32 => {
            let raw = readRaw(path, s, s + size_of::<f32>())?;
            let len = raw.len();
            Value::F32(f32::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "f32" })?))
        }
        META_F64 => {
            let raw = readRaw(path, s, s + size_of::<f64>())?;
            let len = raw.len();
            Value::F64(f64::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "f64" })?))
        }
        META_STRING => {
            let n = size_of::<usize>();
            let strlen = usize::from_le_bytes(readRaw(path, s, s + n)?.try_into().map_err(|_| SimpleDBErr::InvalidLength { len: 0, ctx: "string" })?);
            let raw = readRaw(path, s + n, s + n + strlen)?;
            Value::String(String::from_utf8(raw).map_err(|_| SimpleDBErr::InvalidUtf8)?)
        }
        META_LIST => {
            let len_bytes = readRaw(path, s, s + size_of::<usize>())?;
            let n = size_of::<usize>() + usize::from_le_bytes(len_bytes.try_into().map_err(|_| SimpleDBErr::NotFound("list length is not readable".to_string()))?);
            let mut list: Vec<Value> = Vec::new();
            for _ in 0..n {
                let tag_bytes = readRaw(path, s + size_of::<usize>(), s + size_of::<usize>() + 1)?;
                let t = tag_bytes[0];
                let val = getData(path, t, s + size_of::<usize>() + 1)?;
                list.push(val);
            }

            Value::List(list)
        }
        META_0F => return Err(SimpleDBErr::NotImplemented("yet")),
        _ => return Err(SimpleDBErr::InvalidMetaTag(t)),
    };
    Ok(val)
}

pub fn travel(path: &str) -> Result<(), SimpleDBErr> {
    let fieldMeta = symlink_metadata(path).map_err(|e| SimpleDBErr::Io(format!("{path}: {e}")))?;

    if fieldMeta.is_symlink() {
        print!("\nsymlink -> {}\n", path);
        let target = read_link(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        let target = if target.is_relative() { std::path::Path::new(path).parent().unwrap_or_else(|| std::path::Path::new("")).join(target) } else { target };
        let target = target.to_str().ok_or_else(|| SimpleDBErr::Io("invalid path".to_string()))?;
        travel(target)?;
    } else if fieldMeta.is_file() {
        print!("\nfile -> {}\n", path);

        let met = getMeta(path)?;
        for (t, s) in met {
            let val = getData(path, t, s)?;
            print!("{:?}", val);
        }
    } else if fieldMeta.is_dir() {
        print!("\ndir -> {}\n", path);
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
