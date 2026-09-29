//! WASI (preview 2) backend.
//!
//! Under `wasmtime`/Orivon's host, one `antd` process owns its whole data
//! directory (there is no second process on the same volume to race with),
//! so the whole-file advisory locks this crate exists for have nothing to
//! contend against. Every lock call below is therefore a no-op that always
//! succeeds. `allocate`/`allocated_size` fall back to the file's real length
//! (the closest honest answer WASI's filesystem API can give); `statvfs`
//! reports `Unsupported` rather than inventing a number WASI has no syscall
//! to back.

use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;

pub fn duplicate(file: &File) -> Result<File> {
    file.try_clone()
}

pub fn allocated_size(file: &File) -> Result<u64> {
    file.metadata().map(|m| m.len())
}

pub fn allocate(file: &File, len: u64) -> Result<()> {
    let current = file.metadata()?.len();
    if len > current {
        file.set_len(len)
    } else {
        Ok(())
    }
}

pub fn lock_shared(_file: &File) -> Result<()> {
    Ok(())
}

pub fn lock_exclusive(_file: &File) -> Result<()> {
    Ok(())
}

pub fn try_lock_shared(_file: &File) -> Result<()> {
    Ok(())
}

pub fn try_lock_exclusive(_file: &File) -> Result<()> {
    Ok(())
}

pub fn unlock(_file: &File) -> Result<()> {
    Ok(())
}

pub fn lock_error() -> Error {
    // Never returned by the try_lock_* stubs above (they always succeed),
    // kept only so the trait's `lock_contended_error` symbol still resolves.
    Error::new(
        ErrorKind::WouldBlock,
        "lock contended (unreachable under WASI: locks are no-ops)",
    )
}

pub fn statvfs(_path: &Path) -> Result<crate::FsStats> {
    Err(Error::new(
        ErrorKind::Unsupported,
        "statvfs is not available under WASI preview 2",
    ))
}
