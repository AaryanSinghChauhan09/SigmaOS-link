//! link — create a hard link to an existing file.
#![forbid(unsafe_code)]

use std::fs;
use std::io;

/// Create hard link `new` pointing to `old`.
pub fn link(old: &str, new: &str) -> io::Result<()> {
    fs::hard_link(old, new)
}
