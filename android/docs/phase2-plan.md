# Rencana Fase 2: Bridge UniFFI Multi-Akun, Session, dan UI Shell Compose

Dokumen ini adalah audit API aktual dan rencana kerja Fase 2. Target utama tetap Samsung Galaxy J7 Prime 2016 (`armeabi-v7a`, `minSdk 26`, RAM terbatas); build `arm64-v8a` tetap didukung. Semua kode baru berada di `android/core/`, `android/rust/`, dan `android/app/`. Checkout upstream `../zapfast-plus-core` tidak diubah langsung; perubahan core ditulis di overlay `android/core/` lalu disalin dengan `android/scripts/sync-core.ps1`.

## 1. Audit API Aktual

| Area | Lokasi | Isi yang ditemukan | Catatan untuk Android |
|---|---|---|---|
| Identitas akun | `../zapfast-plus-core/src/model.rs` | `AccountId(String)`; `is_safe` hanya menerima angka tanpa nol di depan; `first` = `"1"` | ID akun aman dipakai sebagai nama folder dan bagian data DTO |
| Roster akun | `src/settings.rs` | `AccountRoster { next_id, active, order }`; `allocate` menghasilkan ID angka; disimpan di `config/accounts.json` lewat `AppDirs::accounts_file` | Mobile butuh registry terenkripsi sendiri, tidak memakai JSON plaintext |
| Setting per akun | `src/settings.rs` | `AccountSettings::load/save` (JSON di `state/accounts/<id>/settings.json`) | Dipakai nanti oleh worker; bukan data sensitif |
| Direktori | `src/paths.rs` | `AppDirs { config, state, cache, runtime }` dengan `discover()` berbasis `directories` desktop; `AccountDirs` punya `state`, `cache`, `session_db()`, `archive_db()` | Mobile perlu root eksplisit dari Kotlin (`filesDir`): `state/accounts/<id>/`, `cache/accounts/<id>/` |
| Backend | `src/backend.rs` | `Backend::spawn(dirs, waker)`, `Command` (mis. `Unlink`, `RemoveAccount`, `PairWithPhone`, `PairCode`), `Event` (mis. `Link(LinkStatus)`, `Me`, `Chats`), `LinkStatus` (`Starting`, `Unlinked`, `Connecting`, `Connected`, `Disconnected`, `PausedDnd`, `LoggedOut`, `Failed`) | Belum dijalankan dari bridge; Slice 2 menghubungkan `Backend` + `Event` ke UniFFI |
| Waker | `src/mobile/waker.rs` | `Waker::new(callback)` memakai `Arc<dyn Fn() + Send + Sync>` | Aman untuk callback Android; tidak membawa `egui`/`fastframe_shell` |
| Kunci rahasia | `src/archive/encryption.rs` | `platform_store()` bail untuk non-desktop; `key_for`/`forget_archive_key` desktop-only | Android: kunci 32 byte dari `KeystoreArchiveKeyStore` Kotlin diteruskan ke Rust; gagal = error |
| SQLCipher | `src/mobile/archive_smoke.rs` | Pola `PRAGMA key = x'..'`, cek `cipher_version`, baca `sqlite_master`, tolak header plaintext | Pola yang sama dipakai registry akun |
| Keystore Android | `android/app/.../KeystoreArchiveKeyStore.kt` | `keyForAccount(accountId)` membungkus kunci acak 32 byte dengan AES-GCM non-exportable; alias = hash SHA-256 accountId | Perlu tambahan `keyForRegistry()` dan `deleteKeyForAccount()` |
| UniFFI | `android/rust/src/lib.rs`, `uniffi.toml` | UniFFI 0.33, binding Kotlin `rocks.zapfast.android.rust`, error `BridgeError::Archive { reason }` | Binding digenerate dengan `uniffi-bindgen` 0.33.0; jangan ubah nama field `reason` |

Kesenjangan utama: belum ada registry akun terenkripsi, belum ada kontrak UniFFI multi-akun, `Backend` belum punya controller mobile, dan UI masih layar smoke Fase 1.

## 2. Kontrak UniFFI Multi-Akun dan Session

### 2.1 Tipe data

- `AccountSummary` (record): `id: String`, `display_name: String`, `created_at: i64`, `last_used_at: i64`, `session_state: AccountSessionState`, `active: bool`.
- `AccountSessionState` (enum): `Unpaired`, `Pairing`, `Linked`, `Disconnected`, `LoggedOut`. Status koneksi runtime (`Connecting`, `Connected`, `Reconnecting`, `Failed`) ditambahkan di Slice 2 setelah `Backend` terhubung.
- `BridgeError` (error): `Archive { reason }`, `Registry { reason }`, dan di Slice 2 `Session { reason }`. Semua pesan aman: tanpa path internal, nomor telepon, isi pesan, atau secret.
- DTO Slice 2+ direncanakan: `PairingView` (QR payload, status, error), `BridgeEvent` (membawa `account_id`), `AppNotification`, dan DTO command/state yang sudah disetujui roadmap (`ChatSummary`, `MessageView`, `MediaRef`, `BackupProgress`).

### 2.2 Fungsi Slice 1 (diimplementasikan sekarang)

- `accounts_list(app_root, registry_key) -> Vec<AccountSummary>`: membaca registry terenkripsi dan mengembalikan semua akun urut ID.
- `account_add(app_root, registry_key, display_name) -> AccountSummary`: alokasi ID angka berikutnya, buat folder `state/accounts/<id>/` dan `cache/accounts/<id>/`, simpan metadata, jadikan akun aktif.
- `account_switch(app_root, registry_key, account_id) -> AccountSummary`: ubah akun aktif dan perbarui `last_used_at`.
- `account_remove(app_root, registry_key, account_id) -> ()`: hapus baris registry, hapus folder state/cache akun itu saja; Kotlin menghapus alias Keystore akun setelah Rust sukses.
- `account_set_session_state(app_root, registry_key, account_id, state) -> AccountSummary`: menyimpan status pairing/login terakhir secara persisten.

### 2.3 Fungsi Slice 2+ (direncanakan)

- `session_connect(account_id)`, `session_disconnect(account_id)`: mengendalikan `Backend` per akun di controller Rust (`HashMap<AccountId, BackendHandle>`).
- `pairing_start(account_id) -> PairingView`, `pairing_status(account_id) -> PairingView`: memetakan `Command::PairWithPhone`/`PairCode` dan `Event::Link`.
- `commands_send(account_id, command)`: meneruskan command tervalidasi ke backend akun yang benar.
- `events_drain() -> Vec<BridgeEvent>` dan callback `EventListener::on_event(event)` yang dibungkus Kotlin menjadi `Flow<BridgeEvent>`; event selalu membawa `account_id`.
- `shutdown()`: menghentikan semua backend dengan rapi.

### 2.4 Penyimpanan dan Kunci

- Registry: `filesDir/state/accounts.db`, SQLCipher dengan kunci 32 byte dari Keystore (ID internal khusus `registry`). Header plaintext ditolak; kunci salah gagal; tidak ada fallback plaintext.
- Per akun: `filesDir/state/accounts/<id>/` (`session.db`, `archive.db`, `settings.json`) dan `filesDir/cache/accounts/<id>/`. Kunci SQLCipher per akun tetap dibungkus Keystore dengan alias unik per ID akun.
- Semua fungsi Rust menerima kunci mentah hanya selama panggilan FFI; Kotlin mengosongkan array kunci di `finally`.

## 3. Strategi Background dan Lifecycle Android (minSdk 26+)

- **Foreground Service** (`ZapFastService`, tipe `specialUse`; tambah `microphone`/`camera` hanya saat panggilan) adalah pemilik koneksi. Protokol WhatsApp membutuhkan socket persisten, sehingga WorkManager yang periodik tidak cukup untuk menerima pesan. Service memegang satu runtime tokio dan `HashMap<AccountId, Backend>`, menampilkan notifikasi persisten dengan jumlah unread, dan memakai `START_STICKY`.
- **Hemat RAM/baterai di J7 Prime**: satu runtime bersama (bukan satu runtime per akun), worker thread terbatas, event berbasis callback/channel (tanpa polling UI), dan cache media dibatasi. UI hanya berlangganan `StateFlow` dari service/bridge.
- **Doze dan reboot**: `BootReceiver` (`RECEIVE_BOOT_COMPLETED`) memulai service bila ada akun; `ConnectivityManager.NetworkCallback` mengirim sinyal reconnect saat jaringan kembali; tombol battery optimization exemption memakai intent sistem (bukan memaksa). Tidak ada dependensi baru bila `JobScheduler` platform cukup.
- **Backup/restore `.zfbackup`**: dijalankan lewat service/foreground task saat pengguna meminta (bukan job periodik), karena butuh SAF, staging, dan swap atomik. WorkManager hanya dipertimbangkan bila nanti ada retry terjadwal yang benar-benar perlu persetujuan pengguna.
- **Izin**: `POST_NOTIFICATIONS`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_SPECIAL_USE`, `RECEIVE_BOOT_COMPLETED`, `INTERNET`, `ACCESS_NETWORK_STATE`; izin kamera/mikrofon/Bluetooth diminta saat fitur dipakai.

## 4. Arsitektur UI Shell Jetpack Compose

- **Navigasi ringan tanpa dependensi baru**: sealed `Route` (`Chats`, `ChatDetailPlaceholder`, `Accounts`, `Settings`) disimpan dengan `rememberSaveable`, bottom navigation 3 tab (Chats, Accounts, Settings), `BackHandler` untuk kembali dari detail. Navigasi ini cukup untuk shell; `navigation-compose` hanya ditambahkan bila layar bertambah dan disetujui.
- **Layar**:
  - `AccountsScreen`: daftar akun dari registry Rust, tombol "Tambah akun" (dialog nama), tombol "Pilih" untuk switch aktif, hapus dengan konfirmasi; status sesi tiap akun.
  - `ChatListScreen`: placeholder daftar chat dengan status akun aktif dan tombol ke detail placeholder.
  - `ChatDetailScreen`: placeholder percakapan.
  - `SettingsScreen`: placeholder opsi GB (anti-delete, view-once, status HD) tanpa toggle palsu.
- **State management**: `AccountsViewModel : ViewModel` mengekspos `StateFlow<AccountsUiState>`; repository memanggil bridge Rust di `Dispatchers.IO`; Compose mengumpulkan state dengan `collectAsState()`. Semua string ada di `res/values/strings.xml` (Indonesia) dan `res/values-en/strings.xml` (Inggris).
- **Keamanan**: UI tidak menyimpan kunci; `AccountRepository` mengambil kunci registry dari `KeystoreArchiveKeyStore`, memanggil bridge, lalu menghapus kunci dari memori. Hapus akun: bridge Rust menghapus data lebih dulu, lalu Keystore menghapus alias akun.

## 5. Urutan Vertical Slice Fase 2

### Slice 1 (dikerjakan sekarang): Registry Akun + Shell Compose

- Modul overlay `android/core/src/mobile/account_registry.rs` (SQLCipher, validasi kunci, isolasi folder akun, test unit).
- Kontrak UniFFI di `android/rust/src/lib.rs`, test integrasi bridge, regenerasi binding Kotlin.
- `KeystoreArchiveKeyStore`: kunci registry dan hapus kunci akun.
- `AccountRepository` + `AccountsViewModel` + shell Compose dengan navigasi ringan.
- Build ulang `.so` `armeabi-v7a` dan `arm64-v8a`, `./gradlew assembleDebug`, uji di emulator.
- Gate: `cargo test` registry + `cargo fmt`/`clippy` desktop, build Gradle, tambah/pilih/hapus akun tersimpan setelah aplikasi ditutup-buka.

### Slice 2: Lifecycle Session dan Event Bridge

- Controller Rust mobile memegang `HashMap<AccountId, Backend>`; `session_connect`/`session_disconnect`; command/event DTO; callback event ke Kotlin `Flow`.
- Test dua akun: buat dua backend, routing command/event membawa `AccountId` benar, hapus satu akun tidak memengaruhi akun lain.
- Perbarui `AccountSessionState` dari `LinkStatus` dan simpan ke registry.

### Slice 3: Foreground Service dan Notifikasi Dasar

- `ZapFastService` (`specialUse`), notifikasi persisten, `BootReceiver`, network callback, permission flow notifikasi.
- UI membaca status service; start/stop service memakai `ServiceController`.

### Slice 4: Pairing QR dan Chat List Nyata

- Layar pairing QR dari core, chat list dari archive/event, chat detail placeholder diganti data nyata.
- Verifikasi di emulator/`armeabi-v7a` dan perangkat nyata.

## 6. Checklist Penerimaan Slice 1

- [ ] Registry menolak kunci salah, kunci bukan 32 byte, dan database plaintext.
- [ ] Akun baru mendapat ID angka aman dan folder terpisah `state/accounts/<id>/` + `cache/accounts/<id>/`.
- [ ] Tambah, daftar, pilih aktif, ubah status sesi, dan hapus akun tetap tersimpan setelah registry dibuka ulang; hapus satu akun tidak menyentuh akun lain.
- [ ] Kotlin memanggil bridge Rust nyata (bukan data mock) untuk daftar akun, tambah, pilih, dan hapus.
- [ ] Binding Kotlin menyesuaikan kontrak baru; build `assembleDebug` sukses untuk kedua ABI.
- [ ] Uji emulator: tambah dua akun, pilih akun lain, tutup-buka aplikasi, akun dan pilihan aktif tetap ada; hapus satu akun dan akun lain tetap ada.
