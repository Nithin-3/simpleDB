use crate::config::{META_BOOL, META_F32, META_F64, META_I8, META_I16, META_I32, META_I64, META_I128, META_LIST, META_STRING, META_U8, META_U16, META_U32, META_U64, META_U128, Value};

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
