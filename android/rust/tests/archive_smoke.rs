use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use zapfast_android::{archive_smoke_read, archive_smoke_write};

fn temp_archive(name: &str) -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("zapfast-smoke-{name}-{nonce}.db"))
}

#[test]
fn smoke_archive_roundtrip_rejects_wrong_key_and_plaintext() {
    let path = temp_archive("roundtrip");
    let key = [7u8; 32];
    let wrong_key = [8u8; 32];

    let written = archive_smoke_write(path.to_string_lossy().into_owned(), key.to_vec()).unwrap();
    assert!(written.contains("SQLCipher"));

    let bytes = fs::read(&path).unwrap();
    assert!(!bytes.starts_with(b"SQLite format 3\0"));
    assert!(!bytes
        .windows(b"zapfast-android-smoke".len())
        .any(|window| window == b"zapfast-android-smoke"));

    let opened = archive_smoke_read(path.to_string_lossy().into_owned(), key.to_vec()).unwrap();
    assert!(opened.contains("opened smoke_test row"));

    let rejected = archive_smoke_read(path.to_string_lossy().into_owned(), wrong_key.to_vec());
    assert!(rejected.is_err());

    let _ = fs::remove_file(path);
}
