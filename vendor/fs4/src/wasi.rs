//! WASI (preview 2) backend.
//!
//! Same rationale as `fs2`'s vendored wasi arm (this workspace vendors
//! both crates for the same target): under wasmtime/Orivon's host one
//! `antd` process owns its whole data directory, so the whole-file
//! advisory locks this trait exists for have nothing to contend
//! against — every lock call is a no-op that always succeeds.
//! `allocate`/`allocated_size` fall back to the file's real length, the
//! closest honest answer WASI's filesystem API can give.
//!
//! Kept independent of `file_ext.rs`'s `unix`/`windows` macro-based
//! `sys` module split (`crate::unix`/`crate::windows` are `cfg(unix)`/
//! `cfg(windows)`-only, neither of which wasi is) rather than adding a
//! third arm there: this crate's generic `sync`/`async-std`/`smol`/
//! `tokio`/`fs-err2`/`fs-err3` file-type matrix is all reached through
//! that split, but antd (the only wasi consumer) only ever uses the
//! plain `sync` `std::fs::File` impl, so this implements only that.

use crate::TryLockError;
use std::fs::File;
use std::io::Result;

/// Extension trait for `std::fs::File` which provides allocation and
/// locking methods — see [`crate::FileExt`] (the non-wasi definition)
/// for the full contract this mirrors.
pub trait FileExt {
    /// Returns the amount of physical space allocated for a file.
    fn allocated_size(&self) -> Result<u64>;
    /// Ensures that at least `len` bytes of disk space are allocated for
    /// the file (WASI has no `fallocate`-style reservation call, so this
    /// simply grows the file to `len` bytes when it is shorter).
    fn allocate(&self, len: u64) -> Result<()>;
    /// No-op under WASI: see the module docs.
    fn lock_shared(&self) -> Result<()>;
    /// No-op under WASI: see the module docs.
    fn lock(&self) -> Result<()>;
    /// No-op under WASI: see the module docs.
    fn try_lock_shared(&self) -> std::result::Result<(), TryLockError>;
    /// No-op under WASI: see the module docs.
    fn try_lock(&self) -> std::result::Result<(), TryLockError>;
    /// No-op under WASI: see the module docs.
    fn unlock(&self) -> Result<()>;
}

impl FileExt for File {
    fn allocated_size(&self) -> Result<u64> {
        self.metadata().map(|m| m.len())
    }

    fn allocate(&self, len: u64) -> Result<()> {
        let current = self.metadata()?.len();
        if len > current {
            self.set_len(len)
        } else {
            Ok(())
        }
    }

    fn lock_shared(&self) -> Result<()> {
        Ok(())
    }

    fn lock(&self) -> Result<()> {
        Ok(())
    }

    fn try_lock_shared(&self) -> std::result::Result<(), TryLockError> {
        Ok(())
    }

    fn try_lock(&self) -> std::result::Result<(), TryLockError> {
        Ok(())
    }

    fn unlock(&self) -> Result<()> {
        Ok(())
    }
}
