#[derive(Debug)]
pub enum FileState {
    Success(Vec<u8>),
    InvalidMeta,
    UnknownFile,
    META(Vec<(usize, usize, u8)>),
    Error(String),
}
