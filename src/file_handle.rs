use crate::error::SimpleDBErr;
use crate::file_read::read_idx;
use fs2::FileExt;
use std::fs::{OpenOptions, read_dir, read_link, symlink_metadata};
use std::path::Path;

pub struct FileLock(std::fs::File);

impl FileLock {
    pub fn exclusive(path: &str) -> Result<Self, SimpleDBErr> {
        let lock_path = format!("{path}.lok");
        if let Some(parent) = Path::new(&lock_path).parent()
            && !parent.as_os_str().is_empty()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        }
        let file = OpenOptions::new().create(true).read(true).write(true).truncate(false).open(&lock_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.lock_exclusive().map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        Ok(Self(file))
    }

    pub fn shared(path: &str) -> Result<Self, SimpleDBErr> {
        let lock_path = format!("{path}.lok");
        if let Some(parent) = Path::new(&lock_path).parent()
            && !parent.as_os_str().is_empty()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        }
        let file = OpenOptions::new().create(true).read(true).write(true).truncate(false).open(&lock_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        file.lock_shared().map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        Ok(Self(file))
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

pub enum PathKind {
    File,
    Dir,
}

pub fn ensure_path(path: &str) -> Result<PathKind, SimpleDBErr> {
    let p = Path::new(path);
    let meta_path = format!("{path}.met");
    let mp = Path::new(&meta_path);

    if p.exists() {
        if p.is_dir() {
            return Ok(PathKind::Dir);
        }
        if p.is_file() {
            if !mp.exists() {
                OpenOptions::new().create(true).write(true).truncate(false).open(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
            }
            return Ok(PathKind::File);
        }
        return Err(SimpleDBErr::InvalidFileType(format!("unknown path type: {path}")));
    }

    if let Some(parent) = p.parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
    {
        std::fs::create_dir_all(parent).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    }
    OpenOptions::new().create(true).write(true).truncate(false).open(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
    OpenOptions::new().create(true).write(true).truncate(false).open(&meta_path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;

    Ok(PathKind::File)
}

pub fn travel(path: &str) -> Result<(), SimpleDBErr> {
    let field_meta = symlink_metadata(path).map_err(|e| SimpleDBErr::Io(format!("{path}: {e}")))?;

    if field_meta.is_symlink() {
        print!("\nsymlink -> {}", path);
        let target = read_link(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        let target = if target.is_relative() { std::path::Path::new(path).parent().unwrap_or_else(|| std::path::Path::new("")).join(target) } else { target };
        let target = target.to_str().ok_or_else(|| SimpleDBErr::Io("invalid path".to_string()))?;
        travel(target)?;
    } else if field_meta.is_file() {
        print!("\nfile -> {}", path);
        let _lock = FileLock::shared(path)?;
        let mut idx = 0;
        while let Ok(v) = read_idx(path, idx, &_lock) {
            println!("\n{:?}", v);
            idx += 1;
        }
    } else if field_meta.is_dir() {
        print!("\ndir -> {}", path);
        let entries = read_dir(path).map_err(|e| SimpleDBErr::Io(e.to_string()))?;
        for entry in entries {
            let entry = entry.map_err(|e| SimpleDBErr::Io(e.to_string()))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == "." || name == ".." || name.ends_with(".met") || name.ends_with(".lok") {
                continue;
            }
            let child = entry.path();
            let child = child.to_str().ok_or_else(|| SimpleDBErr::Io("invalid path".to_string()))?;
            travel(child)?;
        }
    } else {
        return Err(SimpleDBErr::InvalidFileType(format!("unknown file type: {path}")));
    }

    Ok(())
}
