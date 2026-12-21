uniffi::setup_scaffolding!();

use std::fmt;
use std::path::Path;

use zapfast::mobile::{account_registry, archive_smoke};

#[derive(Debug, uniffi::Error)]
pub enum BridgeError {
    Archive { reason: String },
    Registry { reason: String },
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Archive { reason } | Self::Registry { reason } => f.write_str(reason),
        }
    }
}

impl std::error::Error for BridgeError {}

/// Persistent pairing/login state of one account, as shown in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum AccountSessionState {
    Unpaired,
    Pairing,
    Linked,
    Disconnected,
    LoggedOut,
}

impl From<account_registry::SessionState> for AccountSessionState {
    fn from(state: account_registry::SessionState) -> Self {
        use account_registry::SessionState;
        match state {
            SessionState::Unpaired => Self::Unpaired,
            SessionState::Pairing => Self::Pairing,
            SessionState::Linked => Self::Linked,
            SessionState::Disconnected => Self::Disconnected,
            SessionState::LoggedOut => Self::LoggedOut,
        }
    }
}

impl From<AccountSessionState> for account_registry::SessionState {
    fn from(state: AccountSessionState) -> Self {
        use account_registry::SessionState;
        match state {
            AccountSessionState::Unpaired => SessionState::Unpaired,
            AccountSessionState::Pairing => SessionState::Pairing,
            AccountSessionState::Linked => SessionState::Linked,
            AccountSessionState::Disconnected => SessionState::Disconnected,
            AccountSessionState::LoggedOut => SessionState::LoggedOut,
        }
    }
}

/// One account from the encrypted registry.
#[derive(Debug, Clone, uniffi::Record)]
pub struct AccountSummary {
    pub id: String,
    pub display_name: String,
    pub created_at: i64,
    pub last_used_at: i64,
    pub session_state: AccountSessionState,
    pub active: bool,
}

impl From<account_registry::AccountRecord> for AccountSummary {
    fn from(record: account_registry::AccountRecord) -> Self {
        Self {
            id: record.id,
            display_name: record.display_name,
            created_at: record.created_at,
            last_used_at: record.last_used_at,
            session_state: record.session_state.into(),
            active: record.active,
        }
    }
}

fn registry_root(app_root: &str) -> Result<&Path, BridgeError> {
    let path = Path::new(app_root);
    if app_root.is_empty() || !path.is_absolute() {
        return Err(BridgeError::Registry {
            reason: "App root path must be absolute".to_owned(),
        });
    }
    Ok(path)
}

fn registry_error(error: impl fmt::Display) -> BridgeError {
    BridgeError::Registry {
        reason: format!("{error:#}"),
    }
}

#[uniffi::export]
pub fn health_check() -> String {
    "zapfast-android ready".to_owned()
}

/// Creates or opens an encrypted smoke archive with a 32-byte key, writes one row,
/// and closes the database. Never falls back to plaintext.
#[uniffi::export]
pub fn archive_smoke_write(path: String, key: Vec<u8>) -> Result<String, BridgeError> {
    archive_smoke::write(&path, &key).map_err(|error| BridgeError::Archive {
        reason: format!("{error:#}"),
    })
}

/// Opens a smoke archive with a 32-byte key and reads the test row.
/// A wrong key returns an error.
#[uniffi::export]
pub fn archive_smoke_read(path: String, key: Vec<u8>) -> Result<String, BridgeError> {
    archive_smoke::read(&path, &key).map_err(|error| BridgeError::Archive {
        reason: format!("{error:#}"),
    })
}

/// Lists every account in the encrypted registry.
#[uniffi::export]
pub fn accounts_list(
    app_root: String,
    registry_key: Vec<u8>,
) -> Result<Vec<AccountSummary>, BridgeError> {
    let root = registry_root(&app_root)?;
    account_registry::list(root, &registry_key)
        .map(|accounts| accounts.into_iter().map(AccountSummary::from).collect())
        .map_err(registry_error)
}

/// Adds an account, creates its isolated folders, and makes it active.
#[uniffi::export]
pub fn account_add(
    app_root: String,
    registry_key: Vec<u8>,
    display_name: String,
) -> Result<AccountSummary, BridgeError> {
    let root = registry_root(&app_root)?;
    account_registry::add(root, &registry_key, &display_name)
        .map(AccountSummary::from)
        .map_err(registry_error)
}

/// Makes an existing account the active one.
#[uniffi::export]
pub fn account_switch(
    app_root: String,
    registry_key: Vec<u8>,
    account_id: String,
) -> Result<AccountSummary, BridgeError> {
    let root = registry_root(&app_root)?;
    account_registry::activate(root, &registry_key, &account_id)
        .map(AccountSummary::from)
        .map_err(registry_error)
}

/// Saves the pairing/login state of an account.
#[uniffi::export]
pub fn account_set_session_state(
    app_root: String,
    registry_key: Vec<u8>,
    account_id: String,
    state: AccountSessionState,
) -> Result<AccountSummary, BridgeError> {
    let root = registry_root(&app_root)?;
    account_registry::set_session_state(root, &registry_key, &account_id, state.into())
        .map(AccountSummary::from)
        .map_err(registry_error)
}

/// Removes an account's folders and registry entry. The caller deletes the
/// Keystore key only after this returns `Ok`.
#[uniffi::export]
pub fn account_remove(
    app_root: String,
    registry_key: Vec<u8>,
    account_id: String,
) -> Result<(), BridgeError> {
    let root = registry_root(&app_root)?;
    account_registry::remove(root, &registry_key, &account_id).map_err(registry_error)
}
