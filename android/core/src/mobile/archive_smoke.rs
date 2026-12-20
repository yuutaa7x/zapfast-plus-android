//! Minimal SQLCipher archive operations for the Android bridge smoke test.
//!
//! The production account archive uses [`crate::archive::Archive`] with the
//! platform credential store. Android does not have that store yet, so this
//! module provides a small encrypted database that accepts an explicit key from
//! Kotlin. It never falls back to plaintext.

use std::fmt::Write;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, OpenFlags};
use zeroize::Zeroizing;

const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";
const SMOKE_VALUE: &str = "zapfast-android-smoke";

fn validate_key(key: &[u8]) -> Result<()> {
    ensure!(key.len() == 32, "Archive key must be exactly 32 bytes");
    Ok(())
}

fn key_literal(key: &[u8]) -> Zeroizing<String> {
    let mut literal = Zeroizing::new(String::with_capacity(67));
    literal.push_str("x'");
    for byte in key {
        write!(&mut *literal, "{byte:02x}").expect("writing to a String");
    }
    literal.push('\'');
    literal
}

fn reject_plaintext(path: &Path) -> Result<()> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    if file.metadata()?.len() == 0 {
        return Ok(());
    }
    let mut header = [0; 16];
    file.read_exact(&mut header)
        .context("The archive header could not be read")?;
    ensure!(
        &header != SQLITE_HEADER,
        "Refusing to open a plaintext archive"
    );
    Ok(())
}

fn cipher_version(connection: &Connection) -> Result<String> {
    let version: String = connection
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .context("This build does not support encrypted archives")?;
    ensure!(
        !version.is_empty(),
        "This build does not support encrypted archives"
    );
    Ok(version)
}

fn unlock(connection: Connection, key: &[u8]) -> Result<Connection> {
    validate_key(key)?;
    connection.pragma_update(None, "key", &*key_literal(key))?;
    cipher_version(&connection)?;
    // PRAGMA key alone does not verify the key. Read a page before using it.
    connection
        .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
            row.get::<_, i64>(0)
        })
        .context("The archive could not be unlocked with the supplied key")?;
    connection.pragma_update(None, "temp_store", "MEMORY")?;
    Ok(connection)
}

fn open_keyed(path: &Path, key: &[u8]) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    reject_plaintext(path)?;
    let connection = Connection::open(path).context("Could not open archive")?;
    unlock(connection, key)
}

fn verify_encrypted_file(path: &Path) -> Result<()> {
    let bytes = fs::read(path).context("The archive could not be read back")?;
    ensure!(
        bytes.len() >= 16 && &bytes[..16] != SQLITE_HEADER,
        "The archive was written as plaintext"
    );
    ensure!(
        !bytes
            .windows(SMOKE_VALUE.len())
            .any(|window| window == SMOKE_VALUE.as_bytes()),
        "The smoke row was written as plaintext"
    );
    Ok(())
}

/// Opens or creates an encrypted smoke archive, writes one test row, and closes it.
/// Returns a short status line with the SQLCipher version.
pub fn write(path: &str, key: &[u8]) -> Result<String> {
    validate_key(key)?;
    let path = PathBuf::from(path);
    let connection = open_keyed(&path, key)?;
    let version = cipher_version(&connection)?;
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS smoke_test (
                 id INTEGER PRIMARY KEY,
                 value TEXT NOT NULL
             );
             DELETE FROM smoke_test;
             INSERT INTO smoke_test (id, value) VALUES (1, 'zapfast-android-smoke');",
        )
        .context("The smoke row could not be written")?;
    let value: String = connection
        .query_row("SELECT value FROM smoke_test WHERE id = 1", [], |row| {
            row.get(0)
        })
        .context("The smoke row could not be read back")?;
    ensure!(value == SMOKE_VALUE, "The smoke row did not match");
    drop(connection);
    verify_encrypted_file(&path)?;
    Ok(format!("SQLCipher {version}: wrote smoke_test row"))
}

/// Opens an encrypted smoke archive with the supplied key and reads the test row.
/// A wrong key returns an error and never opens a plaintext fallback.
pub fn read(path: &str, key: &[u8]) -> Result<String> {
    validate_key(key)?;
    let path = Path::new(path);
    if !path.try_exists()? {
        bail!("The archive does not exist");
    }
    reject_plaintext(path)?;
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let version = cipher_version(&connection)?;
    let connection = unlock(connection, key)?;
    let value: String = connection
        .query_row("SELECT value FROM smoke_test WHERE id = 1", [], |row| {
            row.get(0)
        })
        .context("The archive could not be unlocked with the supplied key")?;
    ensure!(value == SMOKE_VALUE, "The smoke row did not match");
    Ok(format!("SQLCipher {version}: opened smoke_test row"))
}
