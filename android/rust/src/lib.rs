uniffi::setup_scaffolding!();

use std::fmt;

use zapfast::mobile::archive_smoke;

#[derive(Debug, uniffi::Error)]
pub enum BridgeError {
    Archive { message: String },
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Archive { message } => f.write_str(message),
        }
    }
}

impl std::error::Error for BridgeError {}

#[uniffi::export]
pub fn health_check() -> String {
    "zapfast-android ready".to_owned()
}

/// Creates or opens an encrypted smoke archive with a 32-byte key, writes one row,
/// and closes the database. Never falls back to plaintext.
#[uniffi::export]
pub fn archive_smoke_write(path: String, key: Vec<u8>) -> Result<String, BridgeError> {
    archive_smoke::write(&path, &key).map_err(|error| BridgeError::Archive {
        message: format!("{error:#}"),
    })
}

/// Opens a smoke archive with a 32-byte key and reads the test row.
/// A wrong key returns an error.
#[uniffi::export]
pub fn archive_smoke_read(path: String, key: Vec<u8>) -> Result<String, BridgeError> {
    archive_smoke::read(&path, &key).map_err(|error| BridgeError::Archive {
        message: format!("{error:#}"),
    })
}
