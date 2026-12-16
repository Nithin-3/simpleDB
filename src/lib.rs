pub mod config;
pub mod decoder;
pub mod encode;
pub mod error;
pub mod file_handle;
pub mod file_read;
pub mod file_write;

pub use config::Value;
pub use error::SimpleDBErr;
pub use file_handle::{FileLock, PathKind, ensure_path, travel};
pub use file_read::{read_idx, read_raw};
pub use file_write::{append, connect, delete_field, update_field};

pub fn query() {}
