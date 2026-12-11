use std::mem::size_of;

use crate::config::*;
use crate::error::SimpleDBErr;
use crate::file_handle::FileLock;
use crate::file_read::read_raw;

pub fn payload_len(val: &Value) -> usize {
    match val {
        Value::Bool(_) | Value::U8(_) | Value::I8(_) => size_of::<u8>(),
        Value::U16(_) | Value::I16(_) => size_of::<u16>(),
        Value::U32(_) | Value::I32(_) | Value::F32(_) => size_of::<u32>(),
        Value::U64(_) | Value::I64(_) | Value::F64(_) => size_of::<u64>(),
        Value::U128(_) | Value::I128(_) => size_of::<u128>(),
        Value::String(s) => size_of::<usize>() + s.len(),
        Value::List(items) => {
            let n_bytes = size_of::<usize>();
            let inner: usize = items.iter().map(|i| 1 + payload_len(i)).sum();
            n_bytes + inner
        }
    }
}

pub fn decode(path: &str, t: u8, s: usize, lock: &FileLock) -> Result<Value, SimpleDBErr> {
    let val = match t {
        META_BOOL => Value::Bool(read_raw(path, s, s + size_of::<u8>(), lock)?[0] != 0),
        META_U8 => Value::U8(read_raw(path, s, s + size_of::<u8>(), lock)?[0]),
        META_U16 => {
            let raw = read_raw(path, s, s + size_of::<u16>(), lock)?;
            let len = raw.len();
            Value::U16(u16::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u16" })?))
        }
        META_U32 => {
            let raw = read_raw(path, s, s + size_of::<u32>(), lock)?;
            let len = raw.len();
            Value::U32(u32::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u32" })?))
        }
        META_U64 => {
            let raw = read_raw(path, s, s + size_of::<u64>(), lock)?;
            let len = raw.len();
            Value::U64(u64::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u64" })?))
        }
        META_U128 => {
            let raw = read_raw(path, s, s + size_of::<u128>(), lock)?;
            let len = raw.len();
            Value::U128(u128::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "u128" })?))
        }
        META_I8 => Value::I8(read_raw(path, s, s + size_of::<i8>(), lock)?[0] as i8),
        META_I16 => {
            let raw = read_raw(path, s, s + size_of::<i16>(), lock)?;
            let len = raw.len();
            Value::I16(i16::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i16" })?))
        }
        META_I32 => {
            let raw = read_raw(path, s, s + size_of::<i32>(), lock)?;
            let len = raw.len();
            Value::I32(i32::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i32" })?))
        }
        META_I64 => {
            let raw = read_raw(path, s, s + size_of::<i64>(), lock)?;
            let len = raw.len();
            Value::I64(i64::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i64" })?))
        }
        META_I128 => {
            let raw = read_raw(path, s, s + size_of::<i128>(), lock)?;
            let len = raw.len();
            Value::I128(i128::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "i128" })?))
        }
        META_F32 => {
            let raw = read_raw(path, s, s + size_of::<f32>(), lock)?;
            let len = raw.len();
            Value::F32(f32::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "f32" })?))
        }
        META_F64 => {
            let raw = read_raw(path, s, s + size_of::<f64>(), lock)?;
            let len = raw.len();
            Value::F64(f64::from_le_bytes(raw.try_into().map_err(|_| SimpleDBErr::InvalidLength { len, ctx: "f64" })?))
        }
        META_STRING => {
            let n = size_of::<usize>();
            let strlen = usize::from_le_bytes(read_raw(path, s, s + n, lock)?.try_into().map_err(|_| SimpleDBErr::InvalidLength { len: 0, ctx: "string" })?);
            let raw = read_raw(path, s + n, s + n + strlen, lock)?;
            Value::String(String::from_utf8(raw).map_err(|_| SimpleDBErr::InvalidUtf8)?)
        }
        META_LIST => {
            let len_bytes = read_raw(path, s, s + size_of::<usize>(), lock)?;
            let n = usize::from_le_bytes(len_bytes.try_into().map_err(|_| SimpleDBErr::NotFound("list length is not readable".to_string()))?);
            let mut list: Vec<Value> = Vec::new();
            let mut cursor = s + size_of::<usize>();
            for _ in 0..n {
                let t = read_raw(path, cursor, cursor + 1, lock)?[0];
                cursor += 1;
                let val = decode(path, t, cursor, lock)?;
                cursor += payload_len(&val);
                list.push(val);
            }

            Value::List(list)
        }
        META_0F => return Err(SimpleDBErr::NotImplemented("yet")),
        _ => return Err(SimpleDBErr::InvalidMetaTag(t)),
    };
    Ok(val)
}
