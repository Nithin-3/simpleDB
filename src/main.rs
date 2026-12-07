#![allow(non_snake_case)]

use crate::config::Value;
use crate::error::SimpleDBErr;
use crate::file_handle::travel;
use crate::fileWrite::{append, delField, updateField};

mod config;
mod decoder;
mod encode;
mod error;
mod fileRead;
mod fileWrite;
mod file_handle;

fn main() {
    let list = Value::List(vec![Value::I8(-127), Value::I32(42), Value::F32(43.878087), Value::Bool(true), Value::String("list ulla".to_string())]);
    if let Err(e) = append("./db/user/list76/21", &list, -2) {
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
    println!("\ndone");

    let _ = delField("db",None);
    // let _ = delField("db/user/list76/21", Some(1));
    // let _ = delField("db/user/list76/21", Some(2));
    // let _ = delField("db/user/list76/21", Some(2));
    // println!("\ndeleted");
    let _ = updateField("db/user/list76/21", &Value::U8(33), 0);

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
    println!("\ndone");
}
