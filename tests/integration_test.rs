use pretty_assertions::assert_eq;
use sigmaos_link::{do_link, errno_str, quote_locale, quoteaf};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("siglink-{}-{}", std::process::id(), tag));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn b(p: &Path) -> Vec<u8> {
    p.as_os_str().as_bytes().to_vec()
}

#[test]
fn do_link_creates_hard_link() {
    // Arrange
    let dir = scratch("create");
    let old = dir.join("a");
    let new = dir.join("b");
    fs::write(&old, b"data").unwrap();
    // Act
    do_link(&b(&old), &b(&new)).unwrap();
    // Assert
    assert_eq!(fs::read(&new).unwrap(), b"data");
    assert_eq!(
        fs::metadata(&old).unwrap().ino(),
        fs::metadata(&new).unwrap().ino()
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn do_link_fails_with_eexist() {
    // Arrange
    let dir = scratch("exist");
    let old = dir.join("a");
    let new = dir.join("b");
    fs::write(&old, b"x").unwrap();
    fs::write(&new, b"y").unwrap();
    // Act
    let err = do_link(&b(&old), &b(&new)).unwrap_err();
    // Assert
    assert_eq!(err, libc::EEXIST);
    assert_eq!(fs::read(&new).unwrap(), b"y");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn do_link_missing_source_gives_enoent() {
    // Arrange
    let dir = scratch("enoent");
    // Act
    let err = do_link(b"/nonexistent-siglink", &b(&dir.join("n"))).unwrap_err();
    // Assert
    assert_eq!(err, libc::ENOENT);
    assert_eq!(errno_str(err), b"No such file or directory");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn quoteaf_always_single_quotes() {
    // Arrange / Act / Assert
    assert_eq!(quoteaf(b"plain"), b"'plain'");
    assert_eq!(quoteaf(b"a b"), b"'a b'");
    assert_eq!(quoteaf(b"it's"), b"\"it's\"");
    assert_eq!(quoteaf(b"a\nb"), b"'a'$'\\n''b'");
}

#[test]
fn quote_locale_uses_locale_marks() {
    // Arrange / Act / Assert — C locale yields ASCII quotes.
    let q = quote_locale(b"name");
    assert!(q.starts_with(b"'n") || q.starts_with(&[0xE2, 0x80, 0x98, b'n']));
}
