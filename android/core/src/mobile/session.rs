//! Per-account session lifecycle for the Android bridge.
//!
//! The controller keeps one [`Backend`] per connected account, routes
//! commands to the right account, turns backend link events into neutral
//! session events that always carry the account id, persists the session
//! state in the encrypted account registry, and forwards events to a
//! listener (Kotlin collects them as a `Flow`).

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use zeroize::Zeroizing;

use crate::backend::{Backend, Command, Event, LinkStatus};
use crate::model::AccountId;
use crate::paths::AccountDirs;

use super::account_registry::{self, SessionState};
use super::archive_keys;

/// What happened to one account session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// Matrix of dark modules for a pairing QR code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrCode {
    pub modules: Vec<Vec<bool>>,
}

/// Pairing data exposed to the Android UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairingView {
    pub qr: Option<QrCode>,
    pub pair_code: Option<String>,
    pub pairing_phone: Option<String>,
}

/// Neutral session event that always identifies its account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEvent {
    pub account_id: String,
    pub kind: SessionEventKind,
    pub state: Option<SessionState>,
    pub pairing: Option<PairingView>,
}

/// Commands the bridge may send to one account session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionCommand {
    Reconnect,
    Unlink,
    PairWithPhone { phone: String },
}

impl SessionCommand {
    fn into_command(self) -> Command {
        match self {
            Self::Reconnect => Command::Reconnect,
            Self::Unlink => Command::Unlink,
            Self::PairWithPhone { phone } => Command::PairWithPhone(phone),
        }
    }
}

/// Receives session events on the thread that woke the backend.
pub trait SessionListener: Send + Sync {
    fn on_event(&self, event: SessionEvent);
}

/// Wakes the controller after a backend emitted events.
pub type Notify = Arc<dyn Fn() + Send + Sync>;

type Factory = Box<dyn Fn(AccountDirs, Notify) -> Result<Backend, String> + Send + Sync>;

struct Shared {
    root: PathBuf,
    registry_key: Zeroizing<[u8; 32]>,
    sessions: HashMap<String, Backend>,
    listener: Option<Arc<dyn SessionListener>>,
    queue: VecDeque<SessionEvent>,
}

/// Owns the running backend of every connected account.
pub struct SessionController {
    shared: Arc<Mutex<Shared>>,
    factory: Factory,
}

fn lock(shared: &Arc<Mutex<Shared>>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn account_dirs(root: &Path, id: &AccountId) -> AccountDirs {
    AccountDirs {
        id: id.clone(),
        state: root.join("state").join("accounts").join(id.as_str()),
        cache: root.join("cache").join("accounts").join(id.as_str()),
    }
}

/// Maps a backend link status to the persisted session state.
pub fn session_state_for_link(status: &LinkStatus) -> SessionState {
    match status {
        LinkStatus::Starting | LinkStatus::Connecting => SessionState::Connecting,
        LinkStatus::Unlinked { .. } => SessionState::Pairing,
        LinkStatus::Connected => SessionState::Connected,
        LinkStatus::Disconnected { .. } | LinkStatus::PausedDnd => SessionState::Disconnected,
        LinkStatus::LoggedOut => SessionState::LoggedOut,
        LinkStatus::Failed(_) => SessionState::Failed,
    }
}

/// Extracts pairing data from a link status.
pub fn pairing_for_link(status: &LinkStatus) -> Option<PairingView> {
    match status {
        LinkStatus::Unlinked {
            qr,
            pair_code,
            pairing_phone,
        } => Some(PairingView {
            qr: qr
                .as_deref()
                .and_then(|text| super::qr::modules(text).map(|modules| QrCode { modules })),
            pair_code: pair_code.clone(),
            pairing_phone: pairing_phone.clone(),
        }),
        _ => None,
    }
}

fn deliver(listener: Option<Arc<dyn SessionListener>>, events: Vec<SessionEvent>) {
    if let Some(listener) = listener {
        for event in events {
            listener.on_event(event);
        }
    }
}

fn publish(shared: &Arc<Mutex<Shared>>, events: Vec<SessionEvent>) {
    if events.is_empty() {
        return;
    }
    let listener = {
        let mut guard = lock(shared);
        let listener = guard.listener.clone();
        if listener.is_none() {
            guard.queue.extend(events.iter().cloned());
        }
        listener
    };
    deliver(listener, events);
}

fn drain_shared(shared: &Arc<Mutex<Shared>>) {
    let (events, listener) = {
        let mut guard = lock(shared);
        let ids: Vec<String> = guard.sessions.keys().cloned().collect();
        let mut events = Vec::new();
        for id in ids {
            let polled = match guard.sessions.get(&id) {
                Some(backend) => backend.poll(),
                None => continue,
            };
            for event in polled {
                match event {
                    Event::Link(status) => {
                        let state = session_state_for_link(&status);
                        let pairing = pairing_for_link(&status);
                        if let Err(error) = account_registry::set_session_state(
                            &guard.root,
                            guard.registry_key.as_ref(),
                            &id,
                            state,
                        ) {
                            log::warn!("could not persist the account session state: {error:#}");
                        }
                        events.push(SessionEvent {
                            account_id: id.clone(),
                            kind: SessionEventKind::LinkChanged,
                            state: Some(state),
                            pairing,
                        });
                    }
                    Event::AccountRemoved => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::AccountRemoved,
                        state: None,
                        pairing: None,
                    }),
                    Event::Chats(_) => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::Chats,
                        state: None,
                        pairing: None,
                    }),
                    Event::ChatUpdated(_) => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::ChatUpdated,
                        state: None,
                        pairing: None,
                    }),
                    Event::Messages { .. } => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::Messages,
                        state: None,
                        pairing: None,
                    }),
                    Event::Incoming { .. } => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::Incoming,
                        state: None,
                        pairing: None,
                    }),
                    Event::MessageUpdated(_) => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::MessageUpdated,
                        state: None,
                        pairing: None,
                    }),
                    Event::ChatRemoved { .. } => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::ChatRemoved,
                        state: None,
                        pairing: None,
                    }),
                    Event::ChatCleared { .. } => events.push(SessionEvent {
                        account_id: id.clone(),
                        kind: SessionEventKind::ChatCleared,
                        state: None,
                        pairing: None,
                    }),
                    _ => {}
                }
            }
        }
        let listener = guard.listener.clone();
        if listener.is_none() {
            guard.queue.extend(events.iter().cloned());
        }
        (events, listener)
    };
    deliver(listener, events);
}

fn reconcile_states(shared: &Arc<Mutex<Shared>>) {
    let guard = lock(shared);
    let accounts = match account_registry::list(&guard.root, guard.registry_key.as_ref()) {
        Ok(accounts) => accounts,
        Err(error) => {
            log::warn!("could not read the account registry on session start: {error:#}");
            return;
        }
    };
    for account in accounts {
        let next = match account.session_state {
            SessionState::Connecting | SessionState::Connected => Some(SessionState::Disconnected),
            SessionState::Pairing => Some(SessionState::Unpaired),
            _ => None,
        };
        if let Some(next) = next
            && let Err(error) = account_registry::set_session_state(
                &guard.root,
                guard.registry_key.as_ref(),
                &account.id,
                next,
            )
        {
            log::warn!("could not reset an interrupted session state: {error:#}");
        }
    }
}

fn default_factory() -> Factory {
    #[cfg(not(feature = "desktop"))]
    {
        Box::new(|dirs, notify| {
            let waker = super::waker::Waker::new(move || notify());
            Ok(Backend::spawn(dirs, waker))
        })
    }
    #[cfg(feature = "desktop")]
    {
        Box::new(|_, _| Err("Account sessions are only available in the Android bridge".to_owned()))
    }
}

impl SessionController {
    /// Creates a controller that spawns real backends. On desktop this
    /// constructor exists for compilation only; connect returns an error.
    pub fn new(
        root: PathBuf,
        registry_key: &[u8],
        listener: Option<Arc<dyn SessionListener>>,
    ) -> Result<Self, String> {
        Self::with_factory(root, registry_key, listener, default_factory())
    }

    fn with_factory(
        root: PathBuf,
        registry_key: &[u8],
        listener: Option<Arc<dyn SessionListener>>,
        factory: Factory,
    ) -> Result<Self, String> {
        if registry_key.len() != 32 {
            return Err("Registry key must be exactly 32 bytes".to_owned());
        }
        let mut key = Zeroizing::new([0u8; 32]);
        key.copy_from_slice(registry_key);
        let shared = Arc::new(Mutex::new(Shared {
            root,
            registry_key: key,
            sessions: HashMap::new(),
            listener,
            queue: VecDeque::new(),
        }));
        reconcile_states(&shared);
        Ok(Self { shared, factory })
    }

    /// Starts the backend of one account with its Keystore-unwrapped archive
    /// key. Starting an already running account is a no-op.
    pub fn connect(&self, account_id: &str, archive_key: &[u8]) -> Result<(), String> {
        let id = AccountId::parse(account_id).ok_or_else(|| "Invalid account id".to_owned())?;
        if archive_key.len() != 32 {
            return Err("Archive key must be exactly 32 bytes".to_owned());
        }
        let mut guard = lock(&self.shared);
        if guard.sessions.contains_key(id.as_str()) {
            return Ok(());
        }
        let accounts = account_registry::list(&guard.root, guard.registry_key.as_ref())
            .map_err(|_| "The account registry could not be read".to_owned())?;
        if !accounts.iter().any(|account| account.id == id.as_str()) {
            return Err("The account does not exist".to_owned());
        }
        let dirs = account_dirs(&guard.root, &id);
        dirs.ensure()
            .map_err(|_| "Could not create the account folders".to_owned())?;
        let archive_path = dirs.archive_db();
        archive_keys::register(&archive_path, archive_key)
            .map_err(|_| "Archive key is invalid".to_owned())?;
        let weak = Arc::downgrade(&self.shared);
        let notify: Notify = Arc::new(move || {
            if let Some(shared) = weak.upgrade() {
                drain_shared(&shared);
            }
        });
        let mut backend = match (self.factory)(dirs, notify) {
            Ok(backend) => backend,
            Err(_) => {
                archive_keys::remove(&archive_path);
                return Err("Could not start the account session".to_owned());
            }
        };
        let startup = backend.take_startup();
        if account_registry::set_session_state(
            &guard.root,
            guard.registry_key.as_ref(),
            id.as_str(),
            SessionState::Connecting,
        )
        .is_err()
        {
            archive_keys::remove(&archive_path);
            return Err("The account registry could not be updated".to_owned());
        }
        guard.sessions.insert(id.0.clone(), backend);
        drop(guard);
        publish(
            &self.shared,
            vec![SessionEvent {
                account_id: id.0.clone(),
                kind: SessionEventKind::LinkChanged,
                state: Some(SessionState::Connecting),
                pairing: None,
            }],
        );
        if let Some(startup) = startup {
            let _ = startup.send(());
        }
        Ok(())
    }

    /// Stops the backend of one account and marks it disconnected.
    pub fn disconnect(&self, account_id: &str) -> Result<(), String> {
        let id = AccountId::parse(account_id).ok_or_else(|| "Invalid account id".to_owned())?;
        let backend = { lock(&self.shared).sessions.remove(id.as_str()) };
        let Some(mut backend) = backend else {
            return Ok(());
        };
        backend.shutdown();
        let archive_path = {
            let guard = lock(&self.shared);
            account_dirs(&guard.root, &id).archive_db()
        };
        archive_keys::remove(&archive_path);
        let state = {
            let guard = lock(&self.shared);
            let accounts = account_registry::list(&guard.root, guard.registry_key.as_ref())
                .map_err(|_| "The account registry could not be read".to_owned())?;
            let Some(record) = accounts
                .into_iter()
                .find(|account| account.id == id.as_str())
            else {
                return Ok(());
            };
            let state = if record.session_state == SessionState::Unpaired {
                SessionState::Unpaired
            } else {
                SessionState::Disconnected
            };
            account_registry::set_session_state(
                &guard.root,
                guard.registry_key.as_ref(),
                id.as_str(),
                state,
            )
            .map_err(|_| "The account registry could not be updated".to_owned())?;
            state
        };
        publish(
            &self.shared,
            vec![SessionEvent {
                account_id: id.0.clone(),
                kind: SessionEventKind::LinkChanged,
                state: Some(state),
                pairing: None,
            }],
        );
        Ok(())
    }

    /// Sends a command to one running account session.
    pub fn send_command(&self, account_id: &str, command: SessionCommand) -> Result<(), String> {
        let id = AccountId::parse(account_id).ok_or_else(|| "Invalid account id".to_owned())?;
        let guard = lock(&self.shared);
        let backend = guard
            .sessions
            .get(id.as_str())
            .ok_or_else(|| "The account session is not running".to_owned())?;
        backend.send(command.into_command());
        Ok(())
    }

    /// Stops the account's backend, then removes its folders and registry row.
    pub fn remove_account(&self, account_id: &str) -> Result<(), String> {
        let id = AccountId::parse(account_id).ok_or_else(|| "Invalid account id".to_owned())?;
        let backend = { lock(&self.shared).sessions.remove(id.as_str()) };
        if let Some(mut backend) = backend {
            backend.shutdown();
        }
        let (archive_path, result) = {
            let guard = lock(&self.shared);
            let archive_path = account_dirs(&guard.root, &id).archive_db();
            let result =
                account_registry::remove(&guard.root, guard.registry_key.as_ref(), id.as_str())
                    .map_err(|_| "The account could not be removed".to_owned());
            (archive_path, result)
        };
        result?;
        archive_keys::remove(&archive_path);
        publish(
            &self.shared,
            vec![SessionEvent {
                account_id: id.0.clone(),
                kind: SessionEventKind::AccountRemoved,
                state: None,
                pairing: None,
            }],
        );
        Ok(())
    }

    /// Drains queued events when no listener is attached.
    pub fn events_drain(&self) -> Vec<SessionEvent> {
        let mut guard = lock(&self.shared);
        guard.queue.drain(..).collect()
    }

    /// Stops every backend and drops every registered archive key.
    pub fn shutdown(&self) {
        let (sessions, root) = {
            let mut guard = lock(&self.shared);
            let sessions: Vec<(String, Backend)> = guard.sessions.drain().collect();
            (sessions, guard.root.clone())
        };
        for (id, mut backend) in sessions {
            backend.shutdown();
            if let Some(account_id) = AccountId::parse(&id) {
                archive_keys::remove(&account_dirs(&root, &account_id).archive_db());
            }
        }
    }
}

impl Drop for SessionController {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Sender;

    use tokio::sync::mpsc::UnboundedReceiver;

    use super::*;

    struct Recorder {
        events: Arc<Mutex<Vec<SessionEvent>>>,
    }

    impl SessionListener for Recorder {
        fn on_event(&self, event: SessionEvent) {
            self.events
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .push(event);
        }
    }

    struct Control {
        inbox: UnboundedReceiver<Command>,
        events: Sender<Event>,
        notify: Notify,
    }

    type Controls = Arc<Mutex<HashMap<String, Control>>>;

    fn factory(controls: Controls) -> Factory {
        Box::new(move |dirs: AccountDirs, notify: Notify| {
            let (backend, inbox, events) = Backend::recording_with_events();
            controls
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .insert(
                    dirs.id.as_str().to_owned(),
                    Control {
                        inbox,
                        events,
                        notify,
                    },
                );
            Ok(backend)
        })
    }

    fn recorder() -> (Arc<dyn SessionListener>, Arc<Mutex<Vec<SessionEvent>>>) {
        let events = Arc::new(Mutex::new(Vec::new()));
        (
            Arc::new(Recorder {
                events: events.clone(),
            }),
            events,
        )
    }

    fn setup() -> (tempfile::TempDir, [u8; 32]) {
        let dir = tempfile::tempdir().unwrap();
        let key = [11u8; 32];
        account_registry::add(dir.path(), &key, "Satu").unwrap();
        account_registry::add(dir.path(), &key, "Dua").unwrap();
        (dir, key)
    }

    fn deliver_event(controls: &Controls, account_id: &str, event: Event) {
        let (events, notify) = {
            let guard = controls.lock().unwrap_or_else(|poison| poison.into_inner());
            let control = guard.get(account_id).expect("session must be running");
            (control.events.clone(), control.notify.clone())
        };
        events.send(event).unwrap();
        notify();
    }

    #[test]
    fn link_events_and_commands_route_to_the_right_account() {
        let (dir, key) = setup();
        let controls: Controls = Arc::new(Mutex::new(HashMap::new()));
        let (listener, recorded) = recorder();
        let controller = SessionController::with_factory(
            dir.path().to_path_buf(),
            &key,
            Some(listener),
            factory(controls.clone()),
        )
        .unwrap();

        controller.connect("1", &[21u8; 32]).unwrap();
        controller.connect("2", &[22u8; 32]).unwrap();
        controller.connect("1", &[21u8; 32]).unwrap();
        {
            let events = recorded.lock().unwrap();
            assert_eq!(events.len(), 2);
            assert_eq!(events[0].account_id, "1");
            assert_eq!(events[0].state, Some(SessionState::Connecting));
            assert_eq!(events[1].account_id, "2");
            assert_eq!(events[1].state, Some(SessionState::Connecting));
        }
        recorded.lock().unwrap().clear();

        controller
            .send_command("1", SessionCommand::Reconnect)
            .unwrap();
        controller
            .send_command(
                "2",
                SessionCommand::PairWithPhone {
                    phone: "+628123456789".into(),
                },
            )
            .unwrap();
        controller
            .send_command("2", SessionCommand::Unlink)
            .unwrap();
        {
            let mut controls = controls.lock().unwrap();
            let first = controls.get_mut("1").unwrap();
            assert!(matches!(
                first.inbox.try_recv().unwrap(),
                Command::Reconnect
            ));
            assert!(first.inbox.try_recv().is_err());
            let second = controls.get_mut("2").unwrap();
            assert!(matches!(
                second.inbox.try_recv().unwrap(),
                Command::PairWithPhone(phone) if phone == "+628123456789"
            ));
            assert!(matches!(second.inbox.try_recv().unwrap(), Command::Unlink));
        }

        deliver_event(&controls, "1", Event::Link(LinkStatus::Connected));
        deliver_event(&controls, "2", Event::Link(LinkStatus::LoggedOut));
        {
            let events = recorded.lock().unwrap();
            assert_eq!(events.len(), 2);
            assert_eq!(events[0].account_id, "1");
            assert_eq!(events[0].kind, SessionEventKind::LinkChanged);
            assert_eq!(events[0].state, Some(SessionState::Connected));
            assert_eq!(events[1].account_id, "2");
            assert_eq!(events[1].state, Some(SessionState::LoggedOut));
        }

        let accounts = account_registry::list(dir.path(), &key).unwrap();
        assert_eq!(accounts[0].session_state, SessionState::Connected);
        assert_eq!(accounts[1].session_state, SessionState::LoggedOut);
        assert!(
            controller
                .send_command("99", SessionCommand::Reconnect)
                .is_err()
        );

        controller.disconnect("1").unwrap();
        let accounts = account_registry::list(dir.path(), &key).unwrap();
        assert_eq!(accounts[0].session_state, SessionState::Disconnected);
        assert_eq!(accounts[1].session_state, SessionState::LoggedOut);
        assert!(
            controller
                .send_command("1", SessionCommand::Reconnect)
                .is_err()
        );
        controller
            .send_command("2", SessionCommand::Reconnect)
            .unwrap();
    }

    #[test]
    fn removing_one_account_keeps_the_other_session_running() {
        let (dir, key) = setup();
        let controls: Controls = Arc::new(Mutex::new(HashMap::new()));
        let (listener, recorded) = recorder();
        let controller = SessionController::with_factory(
            dir.path().to_path_buf(),
            &key,
            Some(listener),
            factory(controls.clone()),
        )
        .unwrap();
        controller.connect("1", &[31u8; 32]).unwrap();
        controller.connect("2", &[32u8; 32]).unwrap();
        recorded.lock().unwrap().clear();

        controller.remove_account("1").unwrap();
        assert!(!dir.path().join("state/accounts/1").exists());
        assert!(!dir.path().join("cache/accounts/1").exists());
        assert!(dir.path().join("state/accounts/2").is_dir());
        assert!(
            controller
                .send_command("1", SessionCommand::Reconnect)
                .is_err()
        );
        assert!(archive_keys::key_for(&dir.path().join("state/accounts/1/archive.db")).is_err());
        {
            let events = recorded.lock().unwrap();
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].account_id, "1");
            assert_eq!(events[0].kind, SessionEventKind::AccountRemoved);
        }

        let accounts = account_registry::list(dir.path(), &key).unwrap();
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].id, "2");

        controller
            .send_command("2", SessionCommand::Reconnect)
            .unwrap();
        {
            let mut controls = controls.lock().unwrap();
            assert!(matches!(
                controls.get_mut("2").unwrap().inbox.try_recv().unwrap(),
                Command::Reconnect
            ));
        }
        deliver_event(&controls, "2", Event::Link(LinkStatus::Connected));
        {
            let events = recorded.lock().unwrap();
            assert_eq!(events.len(), 2);
            assert_eq!(events[1].account_id, "2");
            assert_eq!(events[1].state, Some(SessionState::Connected));
        }
        let accounts = account_registry::list(dir.path(), &key).unwrap();
        assert_eq!(accounts[0].session_state, SessionState::Connected);
        assert!(archive_keys::key_for(&dir.path().join("state/accounts/2/archive.db")).is_ok());
    }

    #[test]
    fn events_queue_without_a_listener_and_inputs_are_validated() {
        let (dir, key) = setup();
        let controls: Controls = Arc::new(Mutex::new(HashMap::new()));
        let controller = SessionController::with_factory(
            dir.path().to_path_buf(),
            &key,
            None,
            factory(controls.clone()),
        )
        .unwrap();
        assert!(controller.connect("1", &[1u8; 31]).is_err());
        assert!(controller.connect("../1", &[1u8; 32]).is_err());
        assert!(controller.connect("9", &[1u8; 32]).is_err());
        controller.connect("1", &[41u8; 32]).unwrap();
        let queued = controller.events_drain();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].state, Some(SessionState::Connecting));
        assert!(controller.events_drain().is_empty());

        deliver_event(
            &controls,
            "1",
            Event::Link(LinkStatus::Unlinked {
                qr: Some("qr".into()),
                pair_code: None,
                pairing_phone: None,
            }),
        );
        let queued = controller.events_drain();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].state, Some(SessionState::Pairing));
        let accounts = account_registry::list(dir.path(), &key).unwrap();
        assert_eq!(accounts[0].session_state, SessionState::Pairing);
    }

    #[test]
    fn interrupted_states_are_reconciled_on_start() {
        let (dir, key) = setup();
        account_registry::set_session_state(dir.path(), &key, "1", SessionState::Connected)
            .unwrap();
        account_registry::set_session_state(dir.path(), &key, "2", SessionState::Pairing).unwrap();
        let controls: Controls = Arc::new(Mutex::new(HashMap::new()));
        let _controller = SessionController::with_factory(
            dir.path().to_path_buf(),
            &key,
            None,
            factory(controls),
        )
        .unwrap();
        let accounts = account_registry::list(dir.path(), &key).unwrap();
        assert_eq!(accounts[0].session_state, SessionState::Disconnected);
        assert_eq!(accounts[1].session_state, SessionState::Unpaired);
    }
}
