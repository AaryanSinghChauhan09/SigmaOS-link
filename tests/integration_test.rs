use pretty_assertions::assert_eq;
use sigmaos_link::link;
use std::fs;

#[test]
fn creates_hard_link() {
    let dir = std::env::temp_dir().join(format!("siglink-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let old = dir.join("a");
    let new = dir.join("b");
    fs::write(&old, b"data").unwrap();
    link(old.to_str().unwrap(), new.to_str().unwrap()).unwrap();
    assert_eq!(fs::read(&new).unwrap(), b"data");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn fails_on_missing_source() {
    assert!(link("/nonexistent-siglink", "/tmp/siglink-new").is_err());
}
