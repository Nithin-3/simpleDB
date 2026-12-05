#![allow(dead_code)]

pub const META_SIZE: usize = size_of::<u8>() + size_of::<usize>();
pub const META_BOOL: u8 = 0x00;
pub const META_U8: u8 = 0x01;
pub const META_U16: u8 = 0x02;
pub const META_U32: u8 = 0x03;
pub const META_U64: u8 = 0x04;
pub const META_U128: u8 = 0x05;
pub const META_I8: u8 = 0x06;
pub const META_I16: u8 = 0x07;
pub const META_I32: u8 = 0x08;
pub const META_I64: u8 = 0x09;
pub const META_I128: u8 = 0x0A;
pub const META_F32: u8 = 0x0B;
pub const META_F64: u8 = 0x0C;
pub const META_STRING: u8 = 0x0D;
pub const META_LIST: u8 = 0x0E;
pub const META_0F: u8 = 0x0F;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    F32(f32),
    F64(f64),
    String(String),
    List(Vec<Value>),
}
