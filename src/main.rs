#![allow(non_snake_case)]

// use crate::config::Value;
// use crate::encode::append;
use crate::error::SimpleDBErr;
use crate::file_handle::travel;

mod config;
mod decoder;
mod encode;
mod error;
mod file_handle;

fn main() {
    // let listIn = Value::List(vec![Value::String("ulla ulla".to_string()), Value::Bool(false)]);
    // let list = Value::List(vec![Value::I8(-127), Value::I32(42), Value::F32(43.878087), Value::Bool(true), Value::String("list ulla".to_string()), listIn]);
    // if let Err(e) = append("./db/user/list3", &list) {
    //     match e {
    //         SimpleDBErr::Io(msg) => eprintln!("io: {msg}"),
    //         SimpleDBErr::NotFound(msg) => eprintln!("not found: {msg}"),
    //         SimpleDBErr::InvalidFileType(msg) => eprintln!("invalid file type: {msg}"),
    //         SimpleDBErr::InvalidMeta(msg) => eprintln!("invalid meta: {msg}"),
    //         SimpleDBErr::InvalidRange { s, e } => eprintln!("invalid range: {s}..{e}"),
    //         SimpleDBErr::InvalidLength { len, ctx } => eprintln!("invalid length: {len} in {ctx}"),
    //         SimpleDBErr::InvalidUtf8 => eprintln!("invalid utf8"),
    //         SimpleDBErr::InvalidMetaTag(tag) => eprintln!("invalid meta tag: {tag:#04x}"),
    //         SimpleDBErr::NotImplemented(what) => eprintln!("not implemented: {what}"),
    //     }
    // }
    if let Err(e) = travel("db") {
        match e {
            SimpleDBErr::Io(msg) => eprintln!("io: {msg}"),
            SimpleDBErr::NotFound(msg) => eprintln!("not found: {msg}"),
            SimpleDBErr::InvalidFileType(msg) => eprintln!("invalid file type: {msg}"),
            SimpleDBErr::InvalidMeta(msg) => eprintln!("invalid meta: {msg}"),
            SimpleDBErr::InvalidRange { s, e } => eprintln!("invalid range: {s}..{e}"),
            SimpleDBErr::InvalidLength { len, ctx } => eprintln!("invalid length: {len} in {ctx}"),
            SimpleDBErr::InvalidUtf8 => eprintln!("invalid utf8"),
            SimpleDBErr::InvalidMetaTag(tag) => eprintln!("invalid meta tag: {tag:#04x}"),
            SimpleDBErr::NotImplemented(what) => eprintln!("not implemented: {what}"),
        }
    }
    println!("\n");
}
