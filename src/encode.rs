use crate::config::*;

pub fn get_meta(data: &Value) -> u8 {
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

pub fn get_data(data: Value) -> Vec<u8> {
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
                inner.push(get_meta(&item));
                inner.extend(get_data(item));
                c += 1;
            }
            let mut out = Vec::new();
            out.extend_from_slice(&c.to_le_bytes());
            out.extend_from_slice(&inner);
            out
        }
    }
}
