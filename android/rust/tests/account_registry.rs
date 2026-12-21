use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use zapfast_android::{
    account_add, account_remove, account_set_session_state, account_switch, accounts_list,
    AccountSessionState,
};

fn temp_root(name: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("zapfast-registry-{name}-{nonce}"));
    fs::create_dir_all(&root).unwrap();
    root
}

fn root_string(root: &PathBuf) -> String {
    root.to_string_lossy().into_owned()
}

#[test]
fn account_registry_roundtrip_isolates_folders_and_persists_state() {
    let root = temp_root("roundtrip");
    let app_root = root_string(&root);
    let key = vec![9u8; 32];
    let wrong_key = vec![10u8; 32];

    assert!(accounts_list(app_root.clone(), key.clone())
        .unwrap()
        .is_empty());

    let first = account_add(app_root.clone(), key.clone(), " Pribadi ".into()).unwrap();
    assert_eq!(first.id, "1");
    assert_eq!(first.display_name, "Pribadi");
    assert_eq!(first.session_state, AccountSessionState::Unpaired);
    assert!(first.active);

    let second = account_add(app_root.clone(), key.clone(), "Kerja".into()).unwrap();
    assert_eq!(second.id, "2");
    assert!(second.active);

    assert!(root.join("state/accounts/1").is_dir());
    assert!(root.join("cache/accounts/1").is_dir());
    assert!(root.join("state/accounts/2").is_dir());
    assert!(root.join("cache/accounts/2").is_dir());

    let registry_bytes = fs::read(root.join("state/accounts.db")).unwrap();
    assert!(!registry_bytes.starts_with(b"SQLite format 3\0"));
    assert!(!registry_bytes
        .windows(b"Pribadi".len())
        .any(|window| window == b"Pribadi"));

    assert!(accounts_list(app_root.clone(), wrong_key).is_err());

    let switched = account_switch(app_root.clone(), key.clone(), "1".into()).unwrap();
    assert!(switched.active);
    let pairing = account_set_session_state(
        app_root.clone(),
        key.clone(),
        "2".into(),
        AccountSessionState::Pairing,
    )
    .unwrap();
    assert_eq!(pairing.session_state, AccountSessionState::Pairing);

    let listed = accounts_list(app_root.clone(), key.clone()).unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed.iter().filter(|account| account.active).count(), 1);
    assert!(listed[0].active);
    assert_eq!(listed[1].session_state, AccountSessionState::Pairing);

    account_remove(app_root.clone(), key.clone(), "2".into()).unwrap();
    assert!(!root.join("state/accounts/2").exists());
    assert!(!root.join("cache/accounts/2").exists());
    assert!(root.join("state/accounts/1").is_dir());
    let remaining = accounts_list(app_root.clone(), key.clone()).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, "1");
    assert!(remaining[0].active);

    assert!(account_switch(app_root.clone(), key.clone(), "../1".into()).is_err());
    assert!(accounts_list("relative/root".into(), key).is_err());

    let _ = fs::remove_dir_all(&root);
}
