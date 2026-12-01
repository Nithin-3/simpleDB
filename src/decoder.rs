use std::mem::size_of;

use crate::config::{
    META_0E, META_0F, META_BOOL, META_F32, META_F64, META_I8, META_I16, META_I32, META_I64, META_I128, META_STRING, META_U8, META_U16, META_U32, META_U64,
    META_U128, Value,
};

pub fn decode(data: &[u8]) -> Value {
    if data.is_empty() {
        panic!("Invalid length in <meta>");
    }
    let meta = data[0];
    match meta {
        META_BOOL => {
            // bool
            if data.len() < 1 + size_of::<u8>() {
                panic!("Invalid length in <bool>");
            }
            Value::Bool(data[1] != 0)
        }
        META_U8 => {
            // u8
            if data.len() < 1 + size_of::<u8>() {
                panic!("Invalid length in <u8>");
            }
            Value::U8(data[1])
        }
        META_U16 => {
            // u16
            if data.len() < 1 + size_of::<u16>() {
                panic!("Invalid length in <u16>");
            }
            Value::U16(u16::from_le_bytes(data[1..1 + size_of::<u16>()].try_into().unwrap()))
        }
        META_U32 => {
            // u32
            if data.len() < 1 + size_of::<u32>() {
                panic!("Invalid length in <u32>");
            }
            Value::U32(u32::from_le_bytes(data[1..1 + size_of::<u32>()].try_into().unwrap()))
        }
        META_U64 => {
            // u64
            if data.len() < 1 + size_of::<u64>() {
                panic!("Invalid length in <u64>");
            }
            Value::U64(u64::from_le_bytes(data[1..1 + size_of::<u64>()].try_into().unwrap()))
        }
        META_U128 => {
            // u128
            if data.len() < 1 + size_of::<u128>() {
                panic!("Invalid length in <u128>");
            }
            Value::U128(u128::from_le_bytes(data[1..1 + size_of::<u128>()].try_into().unwrap()))
        }
        META_I8 => {
            // i8
            if data.len() < 1 + size_of::<i8>() {
                panic!("Invalid length in <i8>");
            }
            Value::I8(data[1] as i8)
        }
        META_I16 => {
            // i16
            if data.len() < 1 + size_of::<i16>() {
                panic!("Invalid length in <i16>");
            }
            Value::I16(i16::from_le_bytes(data[1..1 + size_of::<i16>()].try_into().unwrap()))
        }
        META_I32 => {
            // i32
            if data.len() < 1 + size_of::<i32>() {
                panic!("Invalid length in <i32>");
            }
            Value::I32(i32::from_le_bytes(data[1..1 + size_of::<i32>()].try_into().unwrap()))
        }
        META_I64 => {
            // i64
            if data.len() < 1 + size_of::<i64>() {
                panic!("Invalid length in <i64>");
            }
            Value::I64(i64::from_le_bytes(data[1..1 + size_of::<i64>()].try_into().unwrap()))
        }
        META_I128 => {
            // i128
            if data.len() < 1 + size_of::<i128>() {
                panic!("Invalid length in <i128>");
            }
            Value::I128(i128::from_le_bytes(data[1..1 + size_of::<i128>()].try_into().unwrap()))
        }
        META_F32 => {
            // f32
            if data.len() < 1 + size_of::<f32>() {
                panic!("Invalid length in <f32>");
            }
            Value::F32(f32::from_le_bytes(data[1..1 + size_of::<f32>()].try_into().unwrap()))
        }
        META_F64 => {
            // f64
            if data.len() < 1 + size_of::<f64>() {
                panic!("Invalid length in <f64>");
            }
            Value::F64(f64::from_le_bytes(data[1..1 + size_of::<f64>()].try_into().unwrap()))
        }
        META_STRING => {
            // string
            if data.len() < 1 + size_of::<i32>() {
                panic!("Invalid length in <string>");
            }
            let strlen = i32::from_le_bytes(data[1..1 + size_of::<i32>()].try_into().unwrap());
            let strlen = strlen as usize;

            if data.len() < 1 + size_of::<i32>() + strlen {
                panic!("data not found in <string>");
            }

            Value::String(String::from_utf8(data[1 + size_of::<i32>()..1 + size_of::<i32>() + strlen].to_vec()).expect("Invalid UTF-8 string"))
        }
        META_0E | META_0F => {
            panic!("Not implemented this data type");
        }
        _ => panic!("Invalid meta"),
    }
}
