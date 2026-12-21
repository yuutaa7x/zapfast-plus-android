uniffi::setup_scaffolding!();

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use zapfast::archive::Archive;
use zapfast::mobile::{account_registry, archive_smoke, session};
use zapfast::model::{Chat, Content, Message};

#[derive(Debug, uniffi::Error)]
pub enum BridgeError {
    Archive { reason: String },
    Registry { reason: String },
    Session { reason: String },
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Archive { reason } | Self::Registry { reason } | Self::Session { reason } => {
                f.write_str(reason)
            }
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
    Connecting,
    Connected,
    Disconnected,
    LoggedOut,
    Failed,
}

impl From<account_registry::SessionState> for AccountSessionState {
    fn from(state: account_registry::SessionState) -> Self {
        use account_registry::SessionState;
        match state {
            SessionState::Unpaired => Self::Unpaired,
            SessionState::Pairing => Self::Pairing,
            SessionState::Linked => Self::Linked,
            SessionState::Connecting => Self::Connecting,
            SessionState::Connected => Self::Connected,
            SessionState::Disconnected => Self::Disconnected,
            SessionState::LoggedOut => Self::LoggedOut,
            SessionState::Failed => Self::Failed,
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
            AccountSessionState::Connecting => SessionState::Connecting,
            AccountSessionState::Connected => SessionState::Connected,
            AccountSessionState::Disconnected => SessionState::Disconnected,
            AccountSessionState::LoggedOut => SessionState::LoggedOut,
            AccountSessionState::Failed => SessionState::Failed,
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

/// Summary of one chat for Android lists.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ChatSummary {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub last_activity: i64,
    pub unread: u32,
    pub marked_unread: bool,
    pub archived: bool,
    pub pinned: bool,
    pub last_message: Option<String>,
    pub last_from_me: bool,
}

/// One message for Android detail screens.
#[derive(Debug, Clone, uniffi::Record)]
pub struct MessageView {
    pub id: String,
    pub chat_id: String,
    pub sender: String,
    pub sender_name: Option<String>,
    pub from_me: bool,
    pub timestamp: i64,
    pub text: String,
    pub status: String,
    pub edited: bool,
}

impl From<Chat> for ChatSummary {
    fn from(chat: Chat) -> Self {
        Self {
            id: chat.id,
            name: chat.name,
            kind: format!("{:?}", chat.kind),
            last_activity: chat.last_activity,
            unread: chat.unread,
            marked_unread: chat.marked_unread,
            archived: chat.archived,
            pinned: chat.pinned,
            last_message: chat.last.as_ref().map(|last| last.summary.clone()),
            last_from_me: chat.last.as_ref().map(|last| last.from_me).unwrap_or(false),
        }
    }
}

fn message_text(content: &Content) -> String {
    match content {
        Content::Text { text, .. } | Content::Interactive { text, .. } => text.clone(),
        Content::Image { caption, .. } => caption.clone().unwrap_or_else(|| "[Image]".to_owned()),
        Content::Video { caption, .. } => caption.clone().unwrap_or_else(|| "[Video]".to_owned()),
        Content::Audio { .. } => "[Audio]".to_owned(),
        Content::Document { file_name, caption, .. } => {
            caption.clone().unwrap_or_else(|| file_name.clone())
        }
        Content::Sticker { .. } => "[Sticker]".to_owned(),
        Content::StickerPack { name, .. } => name.clone(),
        Content::Location { name, address, .. } => name
            .clone()
            .or_else(|| address.clone())
            .unwrap_or_else(|| "[Location]".to_owned()),
        Content::LiveLocation { .. } => "[Live location]".to_owned(),
        Content::Contact { display_name, .. } => display_name.clone(),
        _ => "[Message]".to_owned(),
    }
}

impl From<Message> for MessageView {
    fn from(message: Message) -> Self {
        Self {
            id: message.id,
            chat_id: message.chat,
            sender: message.sender,
            sender_name: message.sender_name,
            from_me: message.from_me,
            timestamp: message.timestamp,
            text: message_text(&message.content),
            status: format!("{:?}", message.status),
            edited: message.edited,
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

/// Matrix of dark modules for a pairing QR code.
#[derive(Debug, Clone, uniffi::Record)]
pub struct QrCode {
    pub modules: Vec<Vec<bool>>,
}

/// Pairing data exposed to Android.
#[derive(Debug, Clone, uniffi::Record)]
pub struct PairingView {
    pub qr: Option<QrCode>,
    pub pair_code: Option<String>,
    pub pairing_phone: Option<String>,
}

/// What happened to one account session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SessionEventKind {
    LinkChanged,
    AccountRemoved,
    Chats,
    ChatUpdated,
    Messages,
    Incoming,
    MessageUpdated,
    ChatRemoved,
    ChatCleared,
}

/// Session event delivered to Kotlin; always carries its account id.
#[derive(Debug, Clone, uniffi::Record)]
pub struct SessionEvent {
    pub account_id: String,
    pub kind: SessionEventKind,
    pub state: Option<AccountSessionState>,
    pub pairing: Option<PairingView>,
}

/// Command kinds that can be routed to one account session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SessionCommandKind {
    Reconnect,
    Unlink,
    PairWithPhone,
}

/// One command for one account session.
#[derive(Debug, Clone, uniffi::Record)]
pub struct SessionCommand {
    pub kind: SessionCommandKind,
    pub phone: Option<String>,
}

impl TryFrom<SessionCommand> for session::SessionCommand {
    type Error = BridgeError;

    fn try_from(command: SessionCommand) -> Result<Self, Self::Error> {
        match command.kind {
            SessionCommandKind::Reconnect => Ok(session::SessionCommand::Reconnect),
            SessionCommandKind::Unlink => Ok(session::SessionCommand::Unlink),
            SessionCommandKind::PairWithPhone => {
                let phone = command
                    .phone
                    .as_deref()
                    .map(str::trim)
                    .filter(|phone| !phone.is_empty())
                    .ok_or_else(|| BridgeError::Session {
                        reason: "A phone number is required for pairing".to_owned(),
                    })?;
                Ok(session::SessionCommand::PairWithPhone {
                    phone: phone.to_owned(),
                })
            }
        }
    }
}

/// Kotlin callback that receives session events and turns them into a Flow.
#[uniffi::export(callback_interface)]
pub trait SessionEventListener: Send + Sync {
    fn on_event(&self, event: SessionEvent);
}

struct ListenerBridge(Box<dyn SessionEventListener>);

impl session::SessionListener for ListenerBridge {
    fn on_event(&self, event: session::SessionEvent) {
        self.0.on_event(SessionEvent {
            account_id: event.account_id,
            kind: match event.kind {
                session::SessionEventKind::LinkChanged => SessionEventKind::LinkChanged,
                session::SessionEventKind::AccountRemoved => SessionEventKind::AccountRemoved,
                session::SessionEventKind::Chats => SessionEventKind::Chats,
                session::SessionEventKind::ChatUpdated => SessionEventKind::ChatUpdated,
                session::SessionEventKind::Messages => SessionEventKind::Messages,
                session::SessionEventKind::Incoming => SessionEventKind::Incoming,
                session::SessionEventKind::MessageUpdated => SessionEventKind::MessageUpdated,
                session::SessionEventKind::ChatRemoved => SessionEventKind::ChatRemoved,
                session::SessionEventKind::ChatCleared => SessionEventKind::ChatCleared,
            },
            state: event.state.map(AccountSessionState::from),
            pairing: event.pairing.map(|pairing| PairingView {
                qr: pairing.qr.map(|qr| QrCode { modules: qr.modules }),
                pair_code: pairing.pair_code,
                pairing_phone: pairing.pairing_phone,
            }),
        });
    }
}

fn session_error(reason: String) -> BridgeError {
    BridgeError::Session { reason }
}

/// Multi-account session controller: one backend per connected account.
#[derive(uniffi::Object)]
pub struct SessionController {
    inner: session::SessionController,
}

#[uniffi::export]
impl SessionController {
    /// Creates the controller and resets interrupted session states.
    #[uniffi::constructor]
    pub fn new(
        app_root: String,
        registry_key: Vec<u8>,
        listener: Option<Box<dyn SessionEventListener>>,
    ) -> Result<Arc<Self>, BridgeError> {
        let root = registry_root(&app_root)?;
        let listener = listener.map(|listener| {
            Arc::new(ListenerBridge(listener)) as Arc<dyn session::SessionListener>
        });
        let inner = session::SessionController::new(root.to_path_buf(), &registry_key, listener)
            .map_err(session_error)?;
        Ok(Arc::new(Self { inner }))
    }

    /// Starts the backend of one account with its Keystore-unwrapped archive key.
    pub fn connect(&self, account_id: String, archive_key: Vec<u8>) -> Result<(), BridgeError> {
        self.inner
            .connect(&account_id, &archive_key)
            .map_err(session_error)
    }

    /// Stops the backend of one account and marks it disconnected.
    pub fn disconnect(&self, account_id: String) -> Result<(), BridgeError> {
        self.inner.disconnect(&account_id).map_err(session_error)
    }

    /// Routes a command to one running account session.
    pub fn send_command(
        &self,
        account_id: String,
        command: SessionCommand,
    ) -> Result<(), BridgeError> {
        let command = session::SessionCommand::try_from(command)?;
        self.inner
            .send_command(&account_id, command)
            .map_err(session_error)
    }

    /// Stops the account's backend, then removes its folders and registry row.
    pub fn remove_account(&self, account_id: String) -> Result<(), BridgeError> {
        self.inner
            .remove_account(&account_id)
            .map_err(session_error)
    }

    /// Drains queued events when no listener is attached.
    pub fn events_drain(&self) -> Vec<SessionEvent> {
        self.inner
            .events_drain()
            .into_iter()
            .map(|event| SessionEvent {
                account_id: event.account_id,
                kind: match event.kind {
                    session::SessionEventKind::LinkChanged => SessionEventKind::LinkChanged,
                    session::SessionEventKind::AccountRemoved => SessionEventKind::AccountRemoved,
                    session::SessionEventKind::Chats => SessionEventKind::Chats,
                    session::SessionEventKind::ChatUpdated => SessionEventKind::ChatUpdated,
                    session::SessionEventKind::Messages => SessionEventKind::Messages,
                    session::SessionEventKind::Incoming => SessionEventKind::Incoming,
                    session::SessionEventKind::MessageUpdated => SessionEventKind::MessageUpdated,
                    session::SessionEventKind::ChatRemoved => SessionEventKind::ChatRemoved,
                    session::SessionEventKind::ChatCleared => SessionEventKind::ChatCleared,
                },
                state: event.state.map(AccountSessionState::from),
                pairing: event.pairing.map(|pairing| PairingView {
                    qr: pairing.qr.map(|qr| QrCode { modules: qr.modules }),
                    pair_code: pairing.pair_code,
                    pairing_phone: pairing.pairing_phone,
                }),
            })
            .collect()
    }

    /// Stops every backend and drops every registered archive key.
    pub fn shutdown(&self) {
        self.inner.shutdown();
    }
}

/// Registers a 32-byte archive key in the mobile key store.
#[uniffi::export]
pub fn archive_key_register(path: String, key: Vec<u8>) -> Result<(), BridgeError> {
    zapfast::mobile::archive_keys::register(Path::new(&path), &key).map_err(|error| {
        BridgeError::Archive {
            reason: format!("{error:#}"),
        }
    })
}

/// Returns the registered archive key for a path.
#[uniffi::export]
pub fn archive_key_for(path: String) -> Result<Vec<u8>, BridgeError> {
    zapfast::mobile::archive_keys::key_for(Path::new(&path))
        .map(|key| key.to_vec())
        .map_err(|error| BridgeError::Archive {
            reason: format!("{error:#}"),
        })
}

/// Removes a registered archive key.
#[uniffi::export]
pub fn archive_key_remove(path: String) {
    zapfast::mobile::archive_keys::remove(Path::new(&path));
}

/// Opens an encrypted archive and returns its chats.
#[uniffi::export]
pub fn archive_chats(path: String) -> Result<Vec<ChatSummary>, BridgeError> {
    let archive = Archive::open(Path::new(&path)).map_err(|error| BridgeError::Archive {
        reason: format!("{error:#}"),
    })?;
    let chats = archive.chats().map_err(|error| BridgeError::Archive {
        reason: format!("{error}"),
    })?;
    Ok(chats.into_iter().map(ChatSummary::from).collect())
}

/// Opens an encrypted archive and returns recent messages for one chat.
#[uniffi::export]
pub fn archive_messages(
    path: String,
    chat_id: String,
    limit: u32,
) -> Result<Vec<MessageView>, BridgeError> {
    let archive = Archive::open(Path::new(&path)).map_err(|error| BridgeError::Archive {
        reason: format!("{error:#}"),
    })?;
    let messages = archive
        .messages(&chat_id, None, limit as usize)
        .map_err(|error| BridgeError::Archive {
            reason: format!("{error}"),
        })?;
    Ok(messages.into_iter().map(MessageView::from).collect())
}
