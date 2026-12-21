//! In-memory archive key registry for the Android bridge.
//!
//! The 32-byte SQLCipher archive key of each account is unwrapped by Kotlin
//! from Android Keystore and registered here for the lifetime of its
//! session. Core archive code looks up the key by archive path. A missing
//! key is an error: no plaintext fallback exists.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

struct StoredKey {
    key: Zeroizing<[u8; 32]>,
    identity: Option<String>,
}

fn store() -> &'static Mutex<HashMap<PathBuf, StoredKey>> {
    static STORE: OnceLock<Mutex<HashMap<PathBuf, StoredKey>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Canonicalizes the existing ancestor of `path` and appends the missing
/// components, so a lookup still matches after a folder is deleted.
fn normalize(path: &Path) -> PathBuf {
    let mut missing = Vec::new();
    let mut current = path.to_path_buf();
    loop {
        if let Ok(canonical) = std::fs::canonicalize(&current) {
            let mut result = canonical;
            for component in missing.iter().rev() {
                result.push(component);
            }
            return result;
        }
        let Some(name) = current.file_name().map(|name| name.to_os_string()) else {
            return path.to_path_buf();
        };
        missing.push(name);
        let Some(parent) = current.parent() else {
            return path.to_path_buf();
        };
        if parent == current {
            return path.to_path_buf();
        }
        current = parent.to_path_buf();
    }
}

fn copy_key(key: &Zeroizing<[u8; 32]>) -> Zeroizing<[u8; 32]> {
    let mut copy = Zeroizing::new([0u8; 32]);
    copy.copy_from_slice(&key[..]);
    copy
}

fn identity_for(path: &Path) -> Option<String> {
    let parent = path.parent()?;
    let digest = Sha256::digest(parent.canonicalize().ok()?.as_os_str().as_encoded_bytes());
    let mut identity = String::with_capacity(8 + digest.len() * 2);
    identity.push_str("archive-");
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut identity, "{byte:02x}");
    }
    Some(identity)
}

/// Registers the 32-byte key for the archive at `path`.
pub fn register(path: &Path, key: &[u8]) -> Result<()> {
    ensure!(key.len() == 32, "Archive key must be exactly 32 bytes");
    let mut stored = Zeroizing::new([0u8; 32]);
    stored.copy_from_slice(key);
    let mut map = store().lock().unwrap_or_else(|poison| poison.into_inner());
    map.insert(
        normalize(path),
        StoredKey {
            key: stored,
            identity: identity_for(path),
        },
    );
    Ok(())
}

/// Returns the registered key for the archive at `path`.
pub fn key_for(path: &Path) -> Result<Zeroizing<[u8; 32]>> {
    let map = store().lock().unwrap_or_else(|poison| poison.into_inner());
    let stored = map
        .get(&normalize(path))
        .context("No archive key is available for this account")?;
    Ok(copy_key(&stored.key))
}

/// Copies a registered key to another archive path.
pub fn copy(old_archive: &Path, new_archive: &Path) -> Result<()> {
    let mut map = store().lock().unwrap_or_else(|poison| poison.into_inner());
    let stored = map
        .get(&normalize(old_archive))
        .context("No archive key is available for this account")?;
    let copied = StoredKey {
        key: copy_key(&stored.key),
        identity: identity_for(new_archive),
    };
    map.insert(normalize(new_archive), copied);
    Ok(())
}

/// Drops the registered key for the archive at `path`.
pub fn remove(path: &Path) {
    let mut map = store().lock().unwrap_or_else(|poison| poison.into_inner());
    map.remove(&normalize(path));
}

/// Drops every key whose archive identity matches `identity`.
pub fn forget_identity(identity: &str) {
    let mut map = store().lock().unwrap_or_else(|poison| poison.into_inner());
    map.retain(|_, stored| stored.identity.as_deref() != Some(identity));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_bound_to_the_archive_path_and_reject_missing_keys() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("first.db");
        let second = dir.path().join("second.db");
        assert!(key_for(&first).is_err());
        assert!(register(&first, &[1u8; 31]).is_err());
        register(&first, &[2u8; 32]).unwrap();
        assert_eq!(&key_for(&first).unwrap()[..], &[2u8; 32]);
        assert!(key_for(&second).is_err());

        copy(&first, &second).unwrap();
        assert_eq!(&key_for(&second).unwrap()[..], &[2u8; 32]);
        let identity = format!(
            "archive-{}",
            Sha256::digest(
                dir.path()
                    .canonicalize()
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
            )
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
        );
        forget_identity(&identity);
        assert!(key_for(&first).is_err());
        assert!(key_for(&second).is_err());
    }

    #[test]
    fn a_key_is_removed_even_after_its_folder_is_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("account");
        std::fs::create_dir_all(&folder).unwrap();
        let archive = folder.join("archive.db");
        register(&archive, &[5u8; 32]).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        remove(&archive);
        std::fs::create_dir_all(&folder).unwrap();
        assert!(key_for(&archive).is_err());
    }
}
