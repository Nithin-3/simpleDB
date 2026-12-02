use std::mem::size_of;

use crate::config::{META_LIST, META_0F, META_BOOL, META_F32, META_F64, META_I8, META_I16, META_I32, META_I64, META_I128, META_STRING, META_U8, META_U16, META_U32, META_U64, META_U128, Value};
use crate::error::SimpleDBErr;

pub fn decode(data: &[u8]) -> Result<Value, SimpleDBErr> {
    if data.is_empty() {
        return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "meta" });
    }
    let meta = data[0];
    match meta {
        META_BOOL => {
            if data.len() < 1 + size_of::<u8>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "bool" });
            }
            Ok(Value::Bool(data[1] != 0))
        }
        META_U8 => {
            if data.len() < 1 + size_of::<u8>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "u8" });
            }
            Ok(Value::U8(data[1]))
        }
        META_U16 => {
            if data.len() < 1 + size_of::<u16>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "u16" });
            }
            Ok(Value::U16(u16::from_le_bytes(data[1..1 + size_of::<u16>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "u16" })?)))
        }
        META_U32 => {
            if data.len() < 1 + size_of::<u32>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "u32" });
            }
            Ok(Value::U32(u32::from_le_bytes(data[1..1 + size_of::<u32>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "u32" })?)))
        }
        META_U64 => {
            if data.len() < 1 + size_of::<u64>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "u64" });
            }
            Ok(Value::U64(u64::from_le_bytes(data[1..1 + size_of::<u64>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "u64" })?)))
        }
        META_U128 => {
            if data.len() < 1 + size_of::<u128>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "u128" });
            }
            Ok(Value::U128(u128::from_le_bytes(data[1..1 + size_of::<u128>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "u128" })?)))
        }
        META_I8 => {
            if data.len() < 1 + size_of::<i8>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "i8" });
            }
            Ok(Value::I8(data[1] as i8))
        }
        META_I16 => {
            if data.len() < 1 + size_of::<i16>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "i16" });
            }
            Ok(Value::I16(i16::from_le_bytes(data[1..1 + size_of::<i16>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "i16" })?)))
        }
        META_I32 => {
            if data.len() < 1 + size_of::<i32>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "i32" });
            }
            Ok(Value::I32(i32::from_le_bytes(data[1..1 + size_of::<i32>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "i32" })?)))
        }
        META_I64 => {
            if data.len() < 1 + size_of::<i64>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "i64" });
            }
            Ok(Value::I64(i64::from_le_bytes(data[1..1 + size_of::<i64>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "i64" })?)))
        }
        META_I128 => {
            if data.len() < 1 + size_of::<i128>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "i128" });
            }
            Ok(Value::I128(i128::from_le_bytes(data[1..1 + size_of::<i128>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "i128" })?)))
        }
        META_F32 => {
            if data.len() < 1 + size_of::<f32>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "f32" });
            }
            Ok(Value::F32(f32::from_le_bytes(data[1..1 + size_of::<f32>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "f32" })?)))
        }
        META_F64 => {
            if data.len() < 1 + size_of::<f64>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "f64" });
            }
            Ok(Value::F64(f64::from_le_bytes(data[1..1 + size_of::<f64>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "f64" })?)))
        }
        META_STRING => {
            if data.len() < 1 + size_of::<i32>() {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "string" });
            }
            let strlen = i32::from_le_bytes(data[1..1 + size_of::<i32>()].try_into().map_err(|_| SimpleDBErr::InvalidLength { len: data.len(), ctx: "string" })?);
            let strlen = strlen as usize;
            if data.len() < 1 + size_of::<i32>() + strlen {
                return Err(SimpleDBErr::InvalidLength { len: data.len(), ctx: "string" });
            }
            let s = String::from_utf8(data[1 + size_of::<i32>()..1 + size_of::<i32>() + strlen].to_vec()).map_err(|_| SimpleDBErr::InvalidUtf8)?;
            Ok(Value::String(s))
        }
        META_LIST | META_0F => Err(SimpleDBErr::NotImplemented("this meta won't decode any data")),
        _ => Err(SimpleDBErr::InvalidMetaTag(meta)),
    }
}
