#[derive(Debug)]
pub enum SimpleDBErr {
    Io(String),
    NotFound(String),
    InvalidFileType(String),
    InvalidMeta(String),
    InvalidRange { s: usize, e: usize },
    InvalidLength { len: usize, ctx: &'static str },
    InvalidUtf8,
    InvalidMetaTag(u8),
    NotImplemented(&'static str),
}
