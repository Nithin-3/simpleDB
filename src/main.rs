#![allow(non_snake_case)]

mod config;
mod decoder;
mod encode;
mod file_handle;
mod file_state;

use config::Value;
use decoder::decode;
use encode::addMeta;

fn main() {
    let values = vec![
        Value::Bool(true),
        Value::U8(u8::MAX),
        Value::U16(u16::MAX),
        Value::U32(u32::MAX),
        Value::U64(u64::MAX),
        Value::U128(u128::MAX),
        Value::I8(i8::MAX),
        Value::I16(i16::MAX),
        Value::I32(i32::MAX),
        Value::I64(i64::MAX),
        Value::I128(i128::MAX),
        Value::F32(f32::MAX),
        Value::F64(f64::MAX),
        Value::String("vanakam ulagam".to_string()),
    ];

    for v in values {
        let encoded = addMeta(v);
        println!("\n{:?}", encoded);
        let decoded = decode(&encoded);
        println!("{:?}", decoded);
    }
}
