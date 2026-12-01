#[derive(Debug)]
pub enum FileState {
    Closed,
    Success(Vec<u8>),
    Error(#[allow(dead_code)] String),
    Unknown,
}
