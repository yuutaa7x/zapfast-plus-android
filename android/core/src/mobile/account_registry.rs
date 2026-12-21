//! Encrypted multi-account registry for the Android bridge.
//!
//! Account metadata is stored in a SQLCipher database at
//! `<app_root>/state/accounts.db`. The 32-byte key comes from the Android
//! Keystore wrapper in Kotlin. A wrong key, a key with the wrong length, or a
//! plaintext database is rejected; there is no plaintext fallback.

use std::fmt::Write;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use zeroize::Zeroizing;

use crate::model::AccountId;

const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";
const REGISTRY_FILE: &str = "accounts.db";
const ACTIVE_KEY: &str = "active_account";
const NEXT_ID_KEY: &str = "next_id";
const MAX_DISPLAY_NAME_CHARS: usize = 80;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_used_at INTEGER NOT NULL,
    session_state TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);";

/// Persistent pairing/login state of one account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionState {
    Unpaired,
    Pairing,
    Linked,
    Connecting,
    Connected,
    Disconnected,
    LoggedOut,
    Failed,
}

impl SessionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unpaired => "unpaired",
            Self::Pairing => "pairing",
            Self::Linked => "linked",
            Self::Connecting => "connecting",
            Self::Connected => "connected",
            Self::Disconnected => "disconnected",
            Self::LoggedOut => "logged_out",
            Self::Failed => "failed",
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value {
            "unpaired" => Ok(Self::Unpaired),
            "pairing" => Ok(Self::Pairing),
            "linked" => Ok(Self::Linked),
            "connecting" => Ok(Self::Connecting),
            "connected" => Ok(Self::Connected),
            "disconnected" => Ok(Self::Disconnected),
            "logged_out" => Ok(Self::LoggedOut),
            "failed" => Ok(Self::Failed),
            other => bail!("The account registry has an unknown session state: {other}"),
        }
    }
}

/// One account as stored in the encrypted registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountRecord {
    pub id: String,
    pub display_name: String,
    pub created_at: i64,
    pub last_used_at: i64,
    pub session_state: SessionState,
    pub active: bool,
}

struct Registry {
    connection: Connection,
}

impl Registry {
    fn open(root: &Path, key: &[u8]) -> Result<Self> {
        validate_key(key)?;
        let state = root.join("state");
        ensure_private_dir(&state)?;
        let path = state.join(REGISTRY_FILE);
        reject_plaintext(&path)?;
        if !path
            .try_exists()
            .context("Could not inspect the account registry")?
        {
            private_file(&path)?;
        }
        let connection = Connection::open(&path).context("Could not open the account registry")?;
        let connection = unlock(connection, key)?;
        connection
            .execute_batch(SCHEMA)
            .context("The account registry schema could not be prepared")?;
        Ok(Self { connection })
    }

    fn active_id(&self) -> Result<Option<String>> {
        meta_value(&self.connection, ACTIVE_KEY)
    }

    fn record(&self, id: &str, active: Option<&str>) -> Result<AccountRecord> {
        let row = self
            .connection
            .query_row(
                "SELECT id, display_name, created_at, last_used_at, session_state
                 FROM accounts WHERE id = ?1",
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, String>(4)?,
                    ))
                },
            )
            .optional()
            .context("The account registry could not be read")?
            .context("The account does not exist")?;
        Ok(AccountRecord {
            session_state: SessionState::parse(&row.4)?,
            id: row.0,
            display_name: row.1,
            created_at: row.2,
            last_used_at: row.3,
            active: active == Some(id),
        })
    }
}

fn validate_key(key: &[u8]) -> Result<()> {
    ensure!(key.len() == 32, "Registry key must be exactly 32 bytes");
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
        .context("The account registry header could not be read")?;
    ensure!(
        &header != SQLITE_HEADER,
        "Refusing to open a plaintext account registry"
    );
    Ok(())
}

fn private_file(path: &Path) -> Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.open(path) {
        Ok(file) => file.sync_all()?,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

fn ensure_private_dir(path: &Path) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(path)
        .with_context(|| format!("Could not create {}", path.display()))?;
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
        .context("The account registry could not be unlocked with the supplied key")?;
    connection.pragma_update(None, "temp_store", "MEMORY")?;
    Ok(connection)
}

fn meta_value(connection: &Connection, key: &str) -> Result<Option<String>> {
    connection
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .context("The account registry metadata could not be read")
}

fn set_meta(connection: &Connection, key: &str, value: &str) -> Result<()> {
    connection
        .execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .context("The account registry metadata could not be saved")?;
    Ok(())
}

fn lowest_id(connection: &Connection) -> Result<Option<String>> {
    connection
        .query_row(
            "SELECT id FROM accounts ORDER BY CAST(id AS INTEGER), id LIMIT 1",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .context("The account registry could not be read")
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn validate_id(id: &str) -> Result<()> {
    ensure!(AccountId::is_safe(id), "Account id is invalid");
    Ok(())
}

fn validate_display_name(name: &str) -> Result<String> {
    let trimmed = name.trim();
    ensure!(!trimmed.is_empty(), "Account name must not be empty");
    ensure!(
        trimmed.chars().count() <= MAX_DISPLAY_NAME_CHARS,
        "Account name is too long"
    );
    ensure!(
        !trimmed.chars().any(char::is_control),
        "Account name contains control characters"
    );
    Ok(trimmed.to_owned())
}

fn account_folders(root: &Path, id: &str) -> (PathBuf, PathBuf) {
    (
        root.join("state").join("accounts").join(id),
        root.join("cache").join("accounts").join(id),
    )
}

fn remove_folder(path: &Path) -> Result<()> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("Could not remove {}", path.display())),
    }
}

/// Lists all accounts in the encrypted registry, in account id order.
pub fn list(root: &Path, key: &[u8]) -> Result<Vec<AccountRecord>> {
    let registry = Registry::open(root, key)?;
    let active = registry.active_id()?;
    let mut statement = registry
        .connection
        .prepare(
            "SELECT id, display_name, created_at, last_used_at, session_state
             FROM accounts ORDER BY CAST(id AS INTEGER), id",
        )
        .context("The account registry could not be read")?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .context("The account registry could not be read")?;
    let mut accounts = Vec::new();
    for row in rows {
        let row = row.context("The account registry could not be read")?;
        accounts.push(AccountRecord {
            session_state: SessionState::parse(&row.4)?,
            active: active.as_deref() == Some(row.0.as_str()),
            id: row.0,
            display_name: row.1,
            created_at: row.2,
            last_used_at: row.3,
        });
    }
    Ok(accounts)
}

/// Adds an account with the next safe numeric id, creates its isolated
/// folders, and makes it the active account.
pub fn add(root: &Path, key: &[u8], display_name: &str) -> Result<AccountRecord> {
    let display_name = validate_display_name(display_name)?;
    let mut registry = Registry::open(root, key)?;
    let tx = registry
        .connection
        .transaction()
        .context("The account registry could not be updated")?;
    let highest: u32 = tx
        .query_row(
            "SELECT COALESCE(MAX(CAST(id AS INTEGER)), 0) FROM accounts",
            [],
            |row| row.get::<_, i64>(0),
        )
        .context("The account registry could not be read")?
        .max(0) as u32;
    let stored: u32 = meta_value(&tx, NEXT_ID_KEY)?
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1);
    let next_id = stored.max(highest.saturating_add(1)).max(1);
    let id = AccountId(next_id.to_string());
    ensure!(AccountId::is_safe(id.as_str()), "Account id is invalid");
    let now = now_seconds();
    tx.execute(
        "INSERT INTO accounts (id, display_name, created_at, last_used_at, session_state)
         VALUES (?1, ?2, ?3, ?3, ?4)",
        params![
            id.as_str(),
            display_name,
            now,
            SessionState::Unpaired.as_str()
        ],
    )
    .context("The account could not be saved")?;
    set_meta(&tx, NEXT_ID_KEY, &next_id.saturating_add(1).to_string())?;
    set_meta(&tx, ACTIVE_KEY, id.as_str())?;
    let (state_dir, cache_dir) = account_folders(root, id.as_str());
    ensure_private_dir(&state_dir)?;
    ensure_private_dir(&cache_dir)?;
    tx.commit()
        .context("The account registry could not be updated")?;
    Ok(AccountRecord {
        active: true,
        id: id.0,
        display_name,
        created_at: now,
        last_used_at: now,
        session_state: SessionState::Unpaired,
    })
}

/// Makes an existing account the active one.
pub fn activate(root: &Path, key: &[u8], account_id: &str) -> Result<AccountRecord> {
    validate_id(account_id)?;
    let mut registry = Registry::open(root, key)?;
    let tx = registry
        .connection
        .transaction()
        .context("The account registry could not be updated")?;
    let exists: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM accounts WHERE id = ?1",
            params![account_id],
            |row| row.get(0),
        )
        .optional()
        .context("The account registry could not be read")?;
    ensure!(exists.is_some(), "The account does not exist");
    let now = now_seconds();
    tx.execute(
        "UPDATE accounts SET last_used_at = ?1 WHERE id = ?2",
        params![now, account_id],
    )
    .context("The account could not be updated")?;
    set_meta(&tx, ACTIVE_KEY, account_id)?;
    tx.commit()
        .context("The account registry could not be updated")?;
    registry.record(account_id, Some(account_id))
}

/// Saves the pairing/login state of an account.
pub fn set_session_state(
    root: &Path,
    key: &[u8],
    account_id: &str,
    state: SessionState,
) -> Result<AccountRecord> {
    validate_id(account_id)?;
    let mut registry = Registry::open(root, key)?;
    let tx = registry
        .connection
        .transaction()
        .context("The account registry could not be updated")?;
    let exists: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM accounts WHERE id = ?1",
            params![account_id],
            |row| row.get(0),
        )
        .optional()
        .context("The account registry could not be read")?;
    ensure!(exists.is_some(), "The account does not exist");
    tx.execute(
        "UPDATE accounts SET session_state = ?1 WHERE id = ?2",
        params![state.as_str(), account_id],
    )
    .context("The account could not be updated")?;
    tx.commit()
        .context("The account registry could not be updated")?;
    let active = registry.active_id()?;
    registry.record(account_id, active.as_deref())
}

/// Removes an account's folders first, then its registry row. If another
/// account remains and the removed one was active, the lowest remaining id
/// becomes active.
pub fn remove(root: &Path, key: &[u8], account_id: &str) -> Result<()> {
    validate_id(account_id)?;
    let mut registry = Registry::open(root, key)?;
    let exists: Option<i64> = registry
        .connection
        .query_row(
            "SELECT 1 FROM accounts WHERE id = ?1",
            params![account_id],
            |row| row.get(0),
        )
        .optional()
        .context("The account registry could not be read")?;
    ensure!(exists.is_some(), "The account does not exist");
    let (state_dir, cache_dir) = account_folders(root, account_id);
    remove_folder(&state_dir)?;
    remove_folder(&cache_dir)?;
    let tx = registry
        .connection
        .transaction()
        .context("The account registry could not be updated")?;
    tx.execute("DELETE FROM accounts WHERE id = ?1", params![account_id])
        .context("The account could not be removed")?;
    let active = meta_value(&tx, ACTIVE_KEY)?;
    if active.as_deref() == Some(account_id) {
        match lowest_id(&tx)? {
            Some(next) => set_meta(&tx, ACTIVE_KEY, &next)?,
            None => {
                tx.execute("DELETE FROM meta WHERE key = ?1", params![ACTIVE_KEY])
                    .context("The account registry metadata could not be cleared")?;
            }
        }
    }
    tx.commit()
        .context("The account registry could not be updated")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn registry_is_encrypted_and_rejects_wrong_keys_and_plaintext() {
        let dir = temp_root();
        let key = [3u8; 32];
        let account = add(dir.path(), &key, "  Pribadi  ").unwrap();
        assert_eq!(account.id, "1");
        assert_eq!(account.display_name, "Pribadi");
        assert_eq!(account.session_state, SessionState::Unpaired);
        assert!(account.active);

        let path = dir.path().join("state").join(REGISTRY_FILE);
        let bytes = fs::read(&path).unwrap();
        assert!(!bytes.starts_with(SQLITE_HEADER));
        assert!(
            !bytes
                .windows(b"Pribadi".len())
                .any(|window| window == b"Pribadi")
        );

        assert!(list(dir.path(), &[4u8; 32]).is_err());
        assert!(list(dir.path(), &[3u8; 31]).is_err());
        assert!(list(dir.path(), &[]).is_err());

        let plain = temp_root();
        let plain_state = plain.path().join("state");
        fs::create_dir_all(&plain_state).unwrap();
        fs::write(plain_state.join(REGISTRY_FILE), SQLITE_HEADER).unwrap();
        let error = list(plain.path(), &key).unwrap_err();
        assert!(error.to_string().contains("plaintext"));
    }

    #[test]
    fn accounts_persist_with_isolated_folders_and_active_switch() {
        let dir = temp_root();
        let key = [5u8; 32];
        let first = add(dir.path(), &key, "Satu").unwrap();
        let second = add(dir.path(), &key, "Dua").unwrap();
        assert_eq!(first.id, "1");
        assert!(first.active);
        assert_eq!(second.id, "2");
        assert!(second.active);

        for id in ["1", "2"] {
            assert!(dir.path().join("state/accounts").join(id).is_dir());
            assert!(dir.path().join("cache/accounts").join(id).is_dir());
        }

        let listed = list(dir.path(), &key).unwrap();
        assert_eq!(
            listed
                .iter()
                .map(|account| account.id.as_str())
                .collect::<Vec<_>>(),
            ["1", "2"]
        );
        assert_eq!(listed.iter().filter(|account| account.active).count(), 1);
        assert!(listed[1].active);

        let switched = activate(dir.path(), &key, "1").unwrap();
        assert!(switched.active);
        assert_eq!(switched.id, "1");

        let pairing = set_session_state(dir.path(), &key, "1", SessionState::Pairing).unwrap();
        assert_eq!(pairing.session_state, SessionState::Pairing);
        let linked = set_session_state(dir.path(), &key, "2", SessionState::Linked).unwrap();
        assert_eq!(linked.session_state, SessionState::Linked);

        let reopened = list(dir.path(), &key).unwrap();
        assert_eq!(reopened[0].session_state, SessionState::Pairing);
        assert!(reopened[0].active);
        assert_eq!(reopened[1].session_state, SessionState::Linked);
        assert!(!reopened[1].active);

        let third = add(dir.path(), &key, "Tiga").unwrap();
        assert_eq!(third.id, "3");
        assert!(third.active);
    }

    #[test]
    fn remove_deletes_only_the_target_account_folders_and_repairs_active() {
        let dir = temp_root();
        let key = [6u8; 32];
        add(dir.path(), &key, "Satu").unwrap();
        add(dir.path(), &key, "Dua").unwrap();
        let marker = dir.path().join("state/accounts/2/keep.txt");
        fs::write(&marker, "keep").unwrap();

        remove(dir.path(), &key, "2").unwrap();
        assert!(!dir.path().join("state/accounts/2").exists());
        assert!(!dir.path().join("cache/accounts/2").exists());
        assert!(!marker.exists());
        assert!(dir.path().join("state/accounts/1").is_dir());
        let listed = list(dir.path(), &key).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "1");
        assert!(listed[0].active);

        remove(dir.path(), &key, "1").unwrap();
        assert!(list(dir.path(), &key).unwrap().is_empty());
        let third = add(dir.path(), &key, "Tiga").unwrap();
        assert_eq!(third.id, "3");
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let dir = temp_root();
        let key = [7u8; 32];
        add(dir.path(), &key, "Satu").unwrap();
        assert!(add(dir.path(), &key, "   ").is_err());
        assert!(add(dir.path(), &key, "line\nbreak").is_err());
        assert!(add(dir.path(), &key, &"x".repeat(81)).is_err());
        assert!(activate(dir.path(), &key, "../1").is_err());
        assert!(activate(dir.path(), &key, "99").is_err());
        assert!(remove(dir.path(), &key, "../1").is_err());
        assert!(set_session_state(dir.path(), &key, "1", SessionState::LoggedOut).is_ok());
    }
}
