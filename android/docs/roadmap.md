# Technical Execution Roadmap: ZapFast Plus Android Native

## 1. Cara Membaca Roadmap

Roadmap ini mengikuti urutan ketergantungan teknis 1 sampai 8 dari plan sumber. Ini bukan rencana rilis bertahap. Target akhir tetap satu aplikasi Android lengkap yang memuat seluruh scope PRD. Setiap fase menghasilkan deliverable yang bisa diverifikasi, lalu fase berikutnya dibangun di atasnya.

Branch kerja: `dev`. Branch `main` hanya menerima integrasi yang sudah lolos gate. Setiap task di-commit terpisah di `dev` dengan Conventional Commits. Push dan integrasi ke `main` menunggu persetujuan pengguna.

Layout repo adalah overlay. Repo porting hanya berisi `android/`, `.github/workflows` untuk CI, dan dokumen; source core `zapfast-plus` tidak di-commit. `android/upstream.lock` menyimpan SHA commit upstream. Checkout upstream lokal berada di `../zapfast-plus-core` di luar repo; sebelum build atau test core, `android/core/` disalin ke root checkout upstream (path di dalam `android/core/` relatif terhadap root upstream, misalnya `Cargo.toml`, `src/lib.rs`, `src/mobile/`) dengan `android/scripts/sync-core.ps1`. Workflow CI meng-clone `https://github.com/lucasapolinarioo/zapfast-plus.git`, checkout SHA dari `android/upstream.lock`, menerapkan overlay `android/core/`, lalu build Android.

Legenda:

- `[PERLU VERIFIKASI REPO]`: signature, file, atau perilaku yang belum bisa dipastikan dari kode lokal dan harus dicek sebelum edit.
- Gate wajib: perintah dan pengujian yang harus lolos sebelum fase ditandai selesai.

## 2. Urutan Fase dan Ketergantungan

```text
Fase 1: Toolchain Android dan SQLCipher/Keystore
   -> Fase 2: Abstraksi platform, mobile bridge Rust, UniFFI/JNI
        -> Fase 3: Shell Android: service, izin, notifikasi, autostart, penyimpanan
             -> Fase 4: UI Compose dan fitur chat/media/multi-akun
                  -> Fase 5: Status HD tanpa kompresi dan 4 fitur GB lain
                       -> Fase 6: Backup dan restore .zfbackup lewat SAF
                            -> Fase 7: Panggilan suara/video, opsi panggilan, dan audio
                                 -> Fase 8: Integrasi penuh, CI/CD, dan verifikasi perangkat nyata
```

Catatan ketergantungan:

- Fase 4 dan Fase 6 sama-sama membutuhkan bridge Fase 2 dan shell Fase 3.
- Fase 5 membutuhkan upload/download media dan status dari Fase 4.
- Fase 7 membutuhkan service, izin kamera/mikrofon/Bluetooth, dan notifikasi dari Fase 3.
- Fase 8 tidak menambah fitur produk; Fase 8 mematrikan, mengukur, dan membangun artifact.

## 3. Fase 1: Spike Toolchain Android, SQLCipher, dan Keystore

### Tujuan

Membuktikan Rust core dapat di-cross-compile ke Android dan dapat membuka archive SQLCipher dengan kunci dari Android Keystore tanpa fallback plaintext.

### Deliverable

- Overlay core di `android/core/` dan lock SHA upstream di `android/upstream.lock`; checkout upstream berada di `../zapfast-plus-core` dan tidak di-commit.
- Skrip `android/scripts/sync-core.ps1` yang menyalin `android/core/` ke root checkout upstream sebelum build/test dan memeriksa SHA `android/upstream.lock`.
- Crate `android/rust` sebagai cdylib UniFFI/JNI yang menghasilkan `libzapfast_android.so`.
- Overlay fitur `desktop` dan `android` di `android/core/Cargo.toml` dan gating modul di `android/core/src/lib.rs`.
- Abstraksi kunci rahasia yang di Android memakai Keystore dan di desktop memakai keyring existing.
- Aplikasi Android minimal yang bisa memuat `.so` dan menjalankan fungsi uji.
- Laporan toolchain: NDK, target Rust, OpenSSL/SQLCipher, cmake, dan library native.

### Task Teknis

- [x] Catat SHA commit upstream `lucasapolinarioo/zapfast-plus` di `android/upstream.lock`; clone checkout upstream ke `../zapfast-plus-core` pada SHA itu. Jangan commit source upstream ke repo porting.
- [x] Siapkan skrip overlay `android/scripts/sync-core.ps1`: salin isi `android/core/` ke root `../zapfast-plus-core` (path relatif sama dengan root upstream) sebelum build/test; verifikasi SHA lock; checkout bersih pada SHA lock + overlay harus bisa direproduksi.
- [ ] Audit `Cargo.toml` di checkout upstream: daftar dependensi desktop yang harus masuk fitur `desktop` dan dependensi core yang tetap untuk `android`. Simpan perubahan minimal di `android/core/Cargo.toml`. `[PERLU VERIFIKASI REPO]` untuk daftar final crate optional.
- [ ] Ubah `[features]` lewat overlay: `default = ["desktop"]`, tambahkan `desktop` dan `android`. Jaga fitur lain (`voip`, `demo`, dan lain-lain).
- [ ] Audit `src/lib.rs` di checkout upstream; simpan gating di `android/core/src/lib.rs`: bungkus modul desktop dengan `cfg(feature = "desktop")` atau `cfg(not(feature = "android"))`; sisakan core yang dipakai Android. `[PERLU VERIFIKASI REPO]` untuk daftar modul persis.
- [ ] Buat `android/rust/Cargo.toml` dengan `crate-type = ["cdylib", "lib"]`, dependensi `uniffi`, dan path ke checkout core hasil overlay (`../zapfast-plus-core` relatif repo porting). `[PERLU VERIFIKASI REPO]` untuk path dependency final.
- [ ] Buat `android/rust/src/lib.rs` dengan fungsi health check, buka/tutup archive uji, dan error DTO. Signature aktual `[PERLU VERIFIKASI REPO]`.
- [ ] Tambahkan target Rust `aarch64-linux-android` dan `x86_64-linux-android` serta konfigurasi linker NDK.
- [ ] Selesaikan kompilasi native untuk `rusqlite` dengan SQLCipher, OpenSSL/ring, `opus`, `openh264`, `sonora`, dan dependensi `whatsapp-rust` yang aktif. `[PERLU VERIFIKASI REPO]` untuk cara build yang berhasil.
- [ ] Implementasikan pembungkus Keystore per akun: alias unik, kunci AES-GCM non-exportable, enkripsi kunci SQLCipher, dekripsi hanya di proses aplikasi. Tidak ada fallback plaintext.
- [ ] Pastikan kunci selalu terikat pada `AccountId` dan tidak bisa dipakai lintas akun.
- [ ] Buat `android/app` Gradle + Compose minimal yang memanggil health check dan archive uji.
- [ ] Tambahkan unit test Rust untuk: enkripsi/dekripsi kunci, penolakan jika alias tidak ada atau rusak, archive tidak bisa dibuka tanpa kunci.
- [ ] Verifikasi ulang dari checkout upstream bersih pada SHA lock dengan overlay diterapkan, lalu periksa repo porting untuk memastikan tidak ada source core upstream yang ikut ter-commit.

### Dependencies / Blocker

- Akses ke upstream `lucasapolinarioo/zapfast-plus.git` untuk menentukan SHA dan checkout `../zapfast-plus-core`.
- Ketersediaan NDK, cmake, dan compiler C++ untuk openh264/opus/sonora/SQLCipher.
- API SQLCipher/rusqlite yang dipakai core belum diverifikasi untuk build Android. `[PERLU VERIFIKASI REPO]`
- `whatsapp-rust` harus dapat dikompilasi untuk Android. Bila ada dependensi desktop leakage, patch minimal di overlay atau crate wrapper, atau minta perubahan upstream sesuai aturan dependensi repo.

### Exit Criteria / Gate

Jalankan pemeriksaan Rust dari `../zapfast-plus-core` setelah overlay `android/core/` diterapkan; build Android dari repo porting.

- `cargo fmt --all --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo clippy --locked --all-targets --all-features -- -D warnings`
- `cargo test --locked --all-targets`
- `cargo test --locked --all-targets --all-features`
- `RUSTDOCFLAGS='-D warnings' cargo doc --locked --all-features --no-deps`
- Clean checkout pada SHA `android/upstream.lock` + overlay `android/core/` lolos pemeriksaan Rust; repo porting tidak melacak source upstream di luar `android/`.
- Build silang `aarch64-linux-android` dan `x86_64-linux-android` berhasil.
- `./gradlew assembleDebug` berhasil.
- Di perangkat/emulator: aplikasi terbuka, health check lolos, archive uji terenkripsi bisa dibuat dan dibuka dengan Keystore.
- Dicabut/rusak kunci Keystore: archive gagal dibuka, tidak ada file plaintext dibuat.

## 4. Fase 2: Abstraksi Platform dan Mobile Bridge

### Tujuan

Memisahkan dependensi desktop dari core dan menyediakan API UniFFI/JNI yang stabil untuk multi-akun, event, command, state, dan pekerjaan berat.

### Deliverable

- Overlay `android/core/src/mobile/` untuk controller runtime mobile, state akun, DTO event, dan adaptasi `Command`/`Event`; file ini diterapkan ke checkout upstream sebelum build/test.
- API UniFFI di `android/rust` untuk membuat/menghapus akun, mengirim command, polling/streaming event, dan mengelola lifecycle service.
- Abstraksi platform untuk Keystore, filesystem app, waktu, dan audio/video hooks yang tidak membawa tipe desktop.
- Test DTO dan pemetaan event.

### Task Teknis

- [ ] Petakan `AccountId`, `Backend`, `Command`, `Event`, `Chat`, `Message`, `Content`, `CallAction`, `CallEvent`, dan use case UI di core. `[PERLU VERIFIKASI REPO]` untuk field yang diekspos.
- [ ] Buat file overlay `android/core/src/mobile/mod.rs`, `android/core/src/mobile/dto.rs`, `android/core/src/mobile/runtime.rs`, dan modul terkait; terapkan ke checkout upstream untuk build/test. Nama final mengikuti struktur existing.
- [ ] Ganti ketergantungan `Waker` desktop dengan trait/abstraksi callback atau channel yang bisa dipenuhi Android. Jangan mengekspos `egui` atau `fastframe_shell::Waker` ke FFI.
- [ ] Implementasikan controller yang memegang `HashMap<AccountId, BackendHandle>` dan meneruskan `Command` ke backend yang tepat.
- [ ] Implementasikan event queue: event membawa `AccountId`, chat, message, call, backup, dan error; event akun hidden tetap diproses untuk state akun itu tanpa receipt baca.
- [ ] Buat DTO UniFFI stabil: `AccountSummary`, `ChatSummary`, `MessageView`, `MediaRef`, `StatusView`, `CallView`, `BackupProgress`, `AppError`.
- [ ] Aturan ukuran: media dan file lewat path/stream, bukan byte array di DTO. Batas ukuran string dan validasi path.
- [ ] Pindahkan semua pembacaan path Android ke abstraksi `AppPaths` setara `src/paths.rs`, dengan folder `state/accounts/<id>/` dan `cache/accounts/<id>/`.
- [ ] Implementasikan pemetaan `Settings` yang relevan Android: fitur GB, opsi panggilan, locale, dan setting media. `[PERLU VERIFIKASI REPO]` untuk daftar setting existing.
- [ ] Pastikan core `read_sync` tetap memakai mekanisme existing; jangan menulis ulang aturan receipt.
- [ ] Buat test unit pemetaan event dan isolasi akun.
- [ ] Bangkitkan binding UniFFI dan pastikan Gradle/Android memuatnya. `[PERLU VERIFIKASI REPO]` untuk mode binding yang dipilih.

### Dependencies / Blocker

- Fase 1 selesai dan toolchain stabil.
- Ketersediaan UniFFI versi yang cocok dengan Rust toolchain dan Kotlin/Gradle.
- Beberapa modul core desktop mungkin perlu `cfg` kecil dengan interaksi UI. `[PERLU VERIFIKASI REPO]`

### Exit Criteria / Gate

- Semua perintah verifikasi desktop Fase 1 lolos.
- Unit test Rust untuk DTO, isolasi akun, dan event routing lolos.
- Build Android cdylib berhasil dan binding bisa dipanggil dari Kotlin.
- Smoke test: membuat dua backend akun, mengirim command dummy, menerima event dengan `AccountId` benar, dan menghapus satu akun tanpa memengaruhi akun lain.

## 5. Fase 3: Shell Android, Service, Izin, Notifikasi, dan Autostart

### Tujuan

Membangun lifecycle aplikasi Android yang menjalankan core Rust secara andal di background, memberi notifikasi native, meminta izin saat dibutuhkan, dan bertahan terhadap reboot/doze.

### Deliverable

- Foreground service dengan tipe `specialUse` dan runtime tokio.
- Channel notifikasi: pesan (`MessagingStyle`), status, panggilan (`CallStyle`), dan layanan persisten.
- `MainActivity` Compose dan permission flow runtime.
- `ServiceController`/`AppSession` untuk start/stop/restart service saat restore.
- Storage picker dan share intents.
- Boot receiver, network monitor, battery exemption intent.
- Autostart setelah reboot.

### Task Teknis

- [ ] Tambah `AndroidManifest.xml`: izin `POST_NOTIFICATIONS`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_SPECIAL_USE`, `FOREGROUND_SERVICE_MICROPHONE`, `FOREGROUND_SERVICE_CAMERA`, `RECEIVE_BOOT_COMPLETED`, `INTERNET`, `ACCESS_NETWORK_STATE`, `BLUETOOTH_CONNECT`, kamera, mikrofon, dan izin yang memang diperlukan. Tidak minta izin di luar fitur.
- [ ] Deklarasikan service dengan `android:foregroundServiceType="specialUse|microphone|camera"` dan `PROPERTY_SPECIAL_USE_FGS_SUBTYPE` yang sesuai. `[PERLU VERIFIKASI REPO]` untuk aturan Play tidak relevan karena sideload tetapi deklarasi manifest tetap valid.
- [ ] Buat kelas `ZapFastService`: start foreground, buat runtime tokio, muat konfigurasi, buka backend akun, terima command dari bridge, hentikan dengan rapi.
- [ ] Pastikan service menampilkan notifikasi persisten dengan jumlah unread, dan tidak mematikan koneksi saat aplikasi di background.
- [ ] Buat channel notifikasi dengan importance sesuai: pesan high, status default/low, panggilan high dengan suara khusus.
- [ ] Implementasikan notifikasi `MessagingStyle` per akun dengan `tag` berisi `AccountId` dan chat, `PendingIntent` ke `MainActivity` dengan extras `accountId` dan `chatId`, dan `RemoteInput` balas cepat.
- [ ] Pastikan balas cepat dikirim ke akun dan chat yang benar, termasuk saat aplikasi belum terbuka di foreground.
- [ ] Implementasikan `CallStyle` notification builder dengan aksi jawab/tolak, `fullScreenIntent` ke activity panggilan, dan senyap saat panggilan sudah dijawab.
- [ ] Implementasikan runtime permission flow untuk notifikasi, mikrofon, kamera, Bluetooth, dan akses media. Tangani penolakan tanpa crash.
- [ ] Buat mekanisme intent untuk memilih media: Photo Picker, SAF `OpenDocument`, dan sumber kamera.
- [ ] Buat helper MediaStore untuk menyimpan foto/video/status ke galeri/Download dan FileProvider untuk berbagi file.
- [ ] Buat `ConnectivityManager` callback: saat jaringan kembali, kirim command reconnect/ wake ke worker core. Jangan reimplement protokol.
- [ ] Buat `BootReceiver` yang memulai service setelah reboot bila ada akun aktif.
- [ ] Tambahkan opsi permintaan battery optimization exemption lewat intent sistem; tampilkan alasan dan status.
- [ ] Tambahkan UI debug ringan (hanya debug build) untuk health, log path, dan status service; log tidak memuat data sensitif.

### Dependencies / Blocker

- Abstraksi callback Fase 2.
- Android API level dan aturan foreground service yang dipakai. `[PERLU VERIFIKASI REPO]` untuk minSdk/targetSdk.
- Keystore harus tersedia setelah unlock perangkat.

### Exit Criteria / Gate

- Semua pemeriksaan desktop Fase 1 lolos.
- `cargo ndk` build sukses; `./gradlew assembleDebug` sukses.
- Perangkat nyata:
  - Service berjalan foreground dengan notifikasi persisten saat aplikasi di background.
  - Notifikasi `MessagingStyle` menampilkan pesan dan balas cepat mengirim ke chat/akun benar.
  - Panggilan masuk menampilkan `CallStyle` dan full-screen intent saat layar terkunci.
  - Izin diminta tepat waktu; penolakan tidak membuat crash.
  - Service mati dan autostart lagi setelah reboot.
  - Reconnect berjalan setelah mode pesawat dan saat kembali dari doze.

## 6. Fase 4: UI Compose dan Fitur Chat, Media, Multi-Akun

### Tujuan

Membangun seluruh UI Android native dengan anatomi WhatsApp/ZapFast desktop, terhubung ke bridge Fase 2 dan service Fase 3.

### Deliverable

- Aplikasi Compose dengan navigation graph: onboarding/QR, akun, chat list, percakapan, status, panggilan (kerangka), backup, pengaturan.
- Tema ZapFast, komponen pesan, composer, media picker, voice note, picker emoji/sticker/GIF.
- Multi-akun switcher dan penanganan event hidden account.
- Lokalisasi ID dan EN.

### Task Teknis

- [ ] Susun struktur package Kotlin: `ui/theme`, `ui/navigation`, `ui/chat`, `ui/media`, `ui/status`, `ui/accounts`, `ui/settings`, `ui/backup`, `ui/call`, `data`, `service`. Nama final konsisten dengan konvensi Kotlin.
- [ ] Implementasikan tema ZapFast: palet gelap/terang, warna bubble, aksen, tipografi, radius, ikon. Material 3 dipakai untuk kontrol/aksesibilitas saja.
- [ ] Petakan rail desktop ke bottom bar/tab atas: Chats, Calls, Status/Updates, Settings; Starred, Archived, Locked menjadi filter/tab chat sesuai fitur core.
- [ ] Buat layar onboarding: penjelasan izin, pairing QR (termasuk refresh dan status), tambah akun, dan penanganan kegagalan pairing.
- [ ] Buat layar daftar akun/switcher: avatar, nama/nomor, unread per akun, akun aktif, aksi hapus dengan konfirmasi.
- [ ] Buat daftar chat: filter, pencarian, unread, pin/favorite/archive, FAB chat baru, buka chat.
- [ ] Buat layar percakapan: header (nama, status, tombol pencarian/info/panggilan), bubble masuk/keluar, reply, quote, reaction, edit, delete, forward, copy, selectable text, tanggal, status pengiriman.
- [ ] Buat composer: teks multi-baris, lampiran, kamera, emoji, sticker, GIF, voice note record/cancel/send, reply preview, mention.
- [ ] Implementasikan render media: gambar via Coil, video via Media3 ExoPlayer, voice note via Media3 ExoPlayer atau decoder Rust sesuai keputusan, sticker/GIF sesuai dukungan, thumbnail, preview viewer fullscreen.
- [ ] Implementasikan unggah media: pilih dari Photo Picker/SAF, batas ukuran, progres, retry, hapus pesan gagal.
- [ ] Implementasikan voice note recording dengan izin mikrofon dan AudioRecord/AAudio; encode lewat modul `voice` Rust.
- [ ] Implementasikan status viewer: daftar kontak/status, progress bar, tap next/prev, pause saat tahan, balas, dan publisher status foto/video.
- [ ] Implementasikan UI info grup, admin grup, poll, daftar kontak, dialog status, dan indikator unread yang sudah ada di core. Jangan membuat fitur baru yang tidak ada di core.
- [ ] Implementasikan alur event: foreground account mengupdate UI; hidden account hanya update state/notifikasi; emisi receipt mengikuti aturan core.
- [ ] Implementasikan pengaturan: akun, fitur GB, opsi panggilan, lokasi backup, bahasa, dan permintaan battery exemption.
- [ ] Tambahkan string resource ID dan EN untuk semua teks UI.
- [ ] Buat UI preview/demo data sintetis; jangan pakai data chat asli untuk screenshot yang di-commit.

### Dependencies / Blocker

- Fase 2 DTO final dan Fase 3 service/notification/photo picker.
- Ketersediaan library gambar/video di offline Gradle cache atau Maven; hindari menambah dependensi baru bila fitur existing cukup.
- Perbedaan perilaku core desktop vs mobile pada context menu dan shortcut. `[PERLU VERIFIKASI REPO]`

### Exit Criteria / Gate

- Semua pemeriksaan desktop Fase 1 lolos.
- Unit test Kotlin untuk ViewModel/state event routing lolos.
- `./gradlew assembleDebug` dan test Gradle yang relevan lolos.
- Perangkat nyata:
  - Pair akun dan lihat daftar chat.
  - Buka chat, kirim teks, foto, video, dokumen, voice note, sticker, GIF, dan lihat di perangkat kedua.
  - Multi-akun tampil benar; event akun non-aktif tidak memengaruhi layar akun aktif.
  - Rekam dan putar voice note dua arah.
  - Status pengguna dan kontak tampil dan bisa dipublikasikan.
  - UI dirotasi/di-resize tidak crash dan state utama bertahan.

## 7. Fase 5: Status HD Tanpa Kompresi dan Empat Fitur GB Lain

### Tujuan

Mengaktifkan lima fitur GB di UI mobile dan worker, dengan jaminan tidak ada re-encode status yang tidak diketahui pengguna dan tidak ada `ffmpeg`.

### Deliverable

- Anti-delete pesan dan status aktif di Android.
- Preview view-once blur dan pembukaan lokal berulang.
- Profile pairing Android untuk kebutuhan view-once.
- Upload status HD tanpa kompresi untuk file valid; dialog persetujuan eksplisit untuk kasus encode ulang; encoder Media3 Transformer/MediaCodec.
- Test Rust/Kotlin dan verifikasi piksel/ukuran di perangkat tujuan.

### Task Teknis

- [ ] Audit jalur GB di core: `src/gb.rs`, `src/backend/worker.rs`, dan worker status. `[PERLU VERIFIKASI REPO]` untuk fungsi dan field yang sudah ada.
- [ ] Pastikan setting GB tersimpan di core dan tersinkron ke UI Android.
- [ ] Anti-delete pesan: saat `anti_delete_messages` aktif, event revoke dari `whatsapp-rust` tidak menghapus pesan lokal; tandai pesan; UI menampilkan penanda. Gunakan perilaku worker existing bila sudah ada.
- [ ] Anti-delete status: status yang dihapus tetap disimpan dan bisa dilihat; tambahkan penanda dan expired policy yang sesuai core.
- [ ] View-once: pastikan masuknya media view-once diunduh dan disimpan terenkripsi saat `preserve_view_once`; UI menampilkan preview blur tanpa membuka isi.
- [ ] Tombol buka: dekripsi lokal, tampilkan di viewer, catat pembukaan, dan jangan kirim ulang played receipt untuk buka ulang. `[PERLU VERIFIKASI REPO]` untuk API receipt view-once di `whatsapp-rust`.
- [ ] Pastikan pairing default Android memakai `ClientProfile::android` dan tipe perangkat `ANDROID_PHONE`. `[PERLU VERIFIKASI REPO]` untuk lokasi `start_bot`/pairing.
- [ ] Status HD: identifikasi jalur publish status dan metadata media di core. `[PERLU VERIFIKASI REPO]` untuk publisher status aktual.
- [ ] Untuk foto: validasi JPEG dan batas WhatsApp. Jika valid dan dalam batas, kirim byte asli tanpa resize/re-encode. Jika tidak, tampilkan peringatan + minta persetujuan encode ulang HD; hasil encode tidak boleh menggantikan diam-diam.
- [ ] Untuk video: validasi MP4 + H.264 + AAC + batas durasi/ukuran. Jika valid, kirim byte asli tanpa transcode. Jika tidak, tampilkan peringatan + minta persetujuan, lalu encode ke H.264/AAC HD memakai Media3 Transformer/MediaCodec.
- [ ] Pastikan satu opsi kualitas HD di settings/publisher; tidak ada pilihan Tinggi/Asli.
- [ ] Pastikan tidak ada pemanggilan `ffmpeg` di kode Android (`cfg(feature = "android")` tidak memuat modul desktop berbasis ffmpeg).
- [ ] Tambahkan test Rust untuk keputusan tanpa-encode: file valid diteruskan byte-for-byte; file tidak valid memicu error persetujuan.
- [ ] Tambahkan test Kotlin untuk dialog persetujuan dan pembatalan: batal berarti tidak ada upload/encode.
- [ ] Tambahkan logging aman untuk keputusan encode tanpa path pribadi/isi.

### Dependencies / Blocker

- Fase 4 selesai untuk UI upload status dan viewer.
- Media3 Transformer/MediaCodec yang tersedia di perangkat. Fallback software Android boleh tetapi harus disetujui pengguna untuk encode; tanpa fallback diam-diam.
- Validasi format dan batas ukuran harus mengikuti angka di core. `[PERLU VERIFIKASI REPO]` untuk konstanta batas.

### Exit Criteria / Gate

- Semua pemeriksaan desktop Fase 1 lolos.
- `./gradlew assembleDebug` lolos.
- Perangkat nyata:
  - Anti-delete pesan: pesan dihapus pengirim tetap tampil.
  - Anti-delete status: status dihapus tetap tampil.
  - View-once preview blur dan buka; buka ulang minimal dua kali tanpa minta kunci; log tidak menunjukkan receipt ganda.
  - Status foto JPEG valid: ukuran byte dan dimensi di perangkat tujuan sama dengan sumber. Bukti dapat berupa hash file yang diunggah atau perbandingan dimensi/ukuran.
  - Status video MP4 valid: resolusi, durasi, dan ukuran di perangkat tujuan sesuai sumber.
  - File tidak valid: muncul peringatan; batal tidak mengirim apa pun; setuju memicu encode HD lewat Media3.
  - Pemeriksaan binary/log memastikan tidak ada `ffmpeg` di APK.

## 8. Fase 6: Backup dan Restore `.zfbackup` lewat SAF

### Tujuan

Menyediakan backup dan restore aman untuk satu akun atau semua akun menggunakan format `.zfbackup` existing, dengan SAF, staging, validasi, atomic swap, restart service, dan pembersihan sementara.

### Deliverable

- Layar backup/restore Compose.
- Integrasi `Command::ExportBackup`, `Command::RestoreBackup`, `Event::BackupDone`, `Event::RestoreDone`, `Command::RestorePrepared` di worker.
- SAF create/open, password, pilihan akun/semua, progress, error, dan pembersihan.
- Test kegagalan: password salah, file rusak, validasi gagal, tanpa mengubah data live dan tanpa file sementara tersisa.

### Task Teknis

- [ ] Audit alur existing: `src/archive/backup.rs`, `src/backend/worker/backup.rs`, `Command::RestorePrepared`, `Event::BackupDone`, `Event::RestoreDone`. `[PERLU VERIFIKASI REPO]` untuk signature final.
- [ ] Pastikan backup Android menulis ke URI SAF atau file sementara terkelola yang aman; jangan meminta akses seluruh penyimpanan.
- [ ] Implementasikan pemilihan akun atau semua akun dan peringatan bahwa backup berisi data pribadi.
- [ ] Implementasikan progress dari event worker ke UI.
- [ ] Restore: minta password bila backup terenkripsi, validasi di staging, hentikan service/backend akun terkait sebelum swap, jalankan `restore_prepared`, lalu start ulang service.
- [ ] Tangani multi-akun/restore semua akun: bila validasi salah satu gagal, jangan timpa akun mana pun. `[PERLU VERIFIKASI REPO]` untuk dukungan transaksi lintas akun di core.
- [ ] Pastikan kunci SQLCipher akun tujuan ditangani benar: backup dari akun lain harus di-decrypt dan re-encrypt ke kunci akun tujuan, sesuai `archive::backup`. Jangan menyalin kunci Keystore antar akun.
- [ ] Bersihkan staging/temp file di semua jalur sukses/gagal/batal; gunakan `try/finally` Android dan RAII Rust.
- [ ] Tambahkan test Rust untuk round-trip, password salah, file terpotong, dan pembersihan temp.
- [ ] Tambahkan UI error yang jelas tanpa membocorkan isi backup.

### Dependencies / Blocker

- Fase 2 bridge dan Fase 3 service lifecycle.
- Dukungan backup semua akun di core. `[PERLU VERIFIKASI REPO]` bila core hanya mendukung per akun; bungkus orkestrasi tanpa mengubah format.
- SAF dapat mencabut URI setelah proses mati. Simpan URI persistable bila perlu, atau minta ulang.

### Exit Criteria / Gate

- Semua pemeriksaan desktop Fase 1 lolos.
- `./gradlew assembleDebug` lolos.
- Perangkat nyata:
  - Backup satu akun menghasilkan `.zfbackup` yang bisa di-restore.
  - Backup semua akun menghasilkan bundle yang bisa di-restore dengan isolasi akun tetap.
  - Password salah ditolak, data live tidak berubah.
  - File rusak/terpotong ditolak, data live tidak berubah.
  - Restore valid berhasil, service restart, chat kembali tampil.
  - Setelah semua kasus, tidak ada file sementara tersisa di cache.

## 9. Fase 7: Panggilan Suara dan Video, Opsi Panggilan, Audio

### Tujuan

Menghadirkan panggilan suara/video 1:1, grup, dan call link dengan engine `whatsapp-rust`/`voip`, audio Android native + AEC3 Rust, noise suppression cerdas, HD Video Call, dan Data Saver.

### Deliverable

- UI panggilan Compose: masuk, calling, ringing, aktif, diakhiri, daftar perangkat, tile video.
- Audio engine Android: input/output 16 kHz mono `MODE_IN_COMMUNICATION`, routing earpiece/speaker/Bluetooth, AEC3 Rust.
- Notifikasi `CallStyle` + foreground service microphone/camera.
- Implementasi HD Video Call dan Data Saver.
- Noise suppression adaptif dan toggle runtime.

### Task Teknis

- [ ] Audit `src/calls.rs`, `src/backend/worker/calls.rs`, `src/call_audio/{chain,echo,dump}.rs`, `src/video_rate.rs`, `src/camera.rs`, dan `src/call_diag.rs`. `[PERLU VERIFIKASI REPO]` untuk API `voip()` yang tersedia.
- [ ] Implementasikan audio input Android memakai `AudioRecord`/AAudio/Oboe: 16 kHz mono, `VOICE_COMMUNICATION`/`MODE_IN_COMMUNICATION`, frame 10 ms sesuai AEC3. `[PERLU VERIFIKASI REPO]` untuk pilihan Oboe vs API native Kotlin.
- [ ] Implementasikan audio output Android dengan `AudioTrack`/Oboe dan routing earpiece, speaker, Bluetooth, headset.
- [ ] Aktifkan `AcousticEchoCanceler`/`NoiseSuppressor` Android hanya bila eksplisit tidak menggandakan; default matikan AEC Android karena AEC3 Rust sudah berjalan.
- [ ] Hubungkan reference monitor `echo::Tap` ke output panggilan sehingga AEC3 menerima referensi yang benar-benar diputar, bukan antrean.
- [ ] Jalankan `chain.rs` dengan `noise_suppression` adaptif: ukur noise floor/aktivitas, atur strength runtime. Toggle off melewati NS dan tetap menjalankan AEC3. Tambahkan test unit untuk perubahan setting.
- [ ] Pastikan level gain/AGC tidak menaikkan noise berlebihan dan tetap mengikuti perilaku `chain.rs` existing.
- [ ] Implementasikan pipeline video: kamera depan/belakang via Camera2/CameraX, konversi ke YUV420, encoder MediaCodec hardware bila tersedia, fallback openh264 Rust.
- [ ] Implementasikan pacing 30/60 fps berbasis timestamp capture; jangan memakai asumsi 25 fps desktop. `[PERLU VERIFIKASI REPO]` untuk `video_rate.rs` yang dapat dipakai ulang.
- [ ] Implementasikan HD Video Call:
  - [ ] Scan kamera depan dan belakang: daftar resolusi dan dukungan 60 fps.
  - [ ] Pilih target: 60 fps + resolusi tertinggi (1080p lalu 720p) bila didukung; selain itu 30 fps + resolusi tertinggi.
  - [ ] Catat hasil scan (kamera, resolusi, dukungan fps) di log panggilan tanpa data pribadi.
  - [ ] Terapkan adaptive penurunan resolusi/fps saat loss, REMB, suhu, atau beban encoder; tidak ada batas keras fps minimum; log setiap degradasi dan alasan.
  - [ ] Fallback bertahap 1080p -> 720p -> resolusi lebih rendah serta fps turun sampai panggilan tetap jalan.
- [ ] Implementasikan Data Saver:
  - [ ] Panggilan suara: bitrate codec 64 kbps menggantikan 96/128 kbps. `[PERLU VERIFIKASI REPO]` karena API `whatsapp-rust` belum tentu membuka bitrate.
  - [ ] Panggilan video: kurangi bitrate dan resolusi 50% (1080p -> 540p, 720p -> 360p); fps mengikuti target 30/60 dan boleh adaptif turun.
  - [ ] Pastikan setting tidak mengubah panggilan yang sedang berjalan kecuali API mendukung; atau terapkan pada panggilan berikutnya dengan UI yang jujur.
- [ ] Implementasikan UI panggilan: layar masuk/aktif, nama, durasi, status, mute, speaker, kamera on/off, ganti kamera, hangup, tombol jawab/tolak, daftar perangkat, tile video, indikator koneksi.
- [ ] Implementasikan panggilan grup: roster, tile peserta, mute per peserta bila API ada, video from sender; jangan menampilkan kontrol yang tidak didukung library. `[PERLU VERIFIKASI REPO]` untuk `GROUP_CALLS_ENABLED` dan API grup.
- [ ] Implementasikan call link: buka link dan join lewat mekanisme core; tangani waiting room dan hangup.
- [ ] Implementasikan `CallStyle` full-screen notification dan foreground service types `microphone|camera` selama panggilan; lepas tipe saat panggilan berakhir.
- [ ] Tambahkan unit test untuk pemilihan target HD, perhitungan Data Saver, degradasi, dan runtime NS toggle.
- [ ] Tambahkan test integrasi/loopback audio dan video di perangkat atau emulator yang mendukung.

### Dependencies / Blocker

- API bitrate/fps `whatsapp-rust` untuk 64 kbps dan batas fps. `[PERLU VERIFIKASI REPO]`; jika tidak tersedia, ajukan patch upstream atau pin fork yang disetujui sesuai kebijakan repo.
- Dukungan MediaCodec 1080p60 pada perangkat uji. Fallback openh264 mungkin tidak sanggup 1080p60; UI/log harus jujur.
- Ketersediaan Oboe/NDK audio API. `[PERLU VERIFIKASI REPO]`
- Aturan foreground service kamera/mikrofon dari API Android target.
- `voip()` mungkin memerlukan feature Cargo tertentu; pastikan build Android mengaktifkannya tanpa menarik dependensi desktop. `[PERLU VERIFIKASI REPO]`

### Exit Criteria / Gate

- Semua pemeriksaan desktop Fase 1 lolos.
- `cargo ndk` dan `./gradlew assembleDebug` lolos.
- Unit test Rust untuk HD scan/target, Data Saver, NS adaptive, dan fallback lolos.
- Perangkat nyata:
  - Panggilan suara 1:1 dua arah, earpiece/speaker/Bluetooth.
  - Panggilan video 1:1 dua arah, kamera depan/belakang.
  - Panggilan grup suara dan video, call link.
  - Panggilan masuk saat layar mati membuka layar panggilan dan berdering.
  - Panggilan tetap tersambung saat aplikasi di background dan setelah layar mati.
  - HD Video Call: log menunjukkan keputusan 60 vs 30 fps dan resolusi target; penurunan adaptif tercatat.
  - Data Saver: bitrate audio 64 kbps terukur; video bitrate/resolusi turun 50% terukur; fps target/adaptif tercatat.
  - Toggle noise suppression mengubah perilaku audio (bandingkan noise floor/rekaman uji); AEC3 tetap aktif.
  - Audio tidak bergema pada speaker phone di perangkat uji.

## 10. Fase 8: Integrasi Penuh, CI/CD, dan Verifikasi Perangkat Nyata

### Tujuan

Menyatukan semua fase menjadi satu aplikasi lengkap, membangun APK arm64 otomatis, dan membuktikan seluruh acceptance criteria di perangkat nyata.

### Deliverable

- Workflow GitHub Actions untuk pemeriksaan, build APK arm64 signed, dan upload artifact/release pribadi.
- Seluruh suite test dan dokumentasi.
- Laporan verifikasi perangkat nyata dengan hasil terukur.
- Tag atau rilis pribadi bila diminta pengguna.

### Task Teknis

- [ ] Pastikan `dev` sudah memuat semua commit topik; integrasikan ke `main` hanya setelah semua gate lolos dan pengguna setuju.
- [ ] Buat workflow `.github/workflows/android.yml`:
  - Trigger push ke `main` dan `workflow_dispatch`.
  - Job Rust desktop checks: clone upstream, checkout SHA dari `android/upstream.lock` (detached), salin overlay `android/core/` ke root checkout upstream, lalu jalankan enam perintah pemeriksaan Rust dari checkout tersebut.
  - Job setup JDK, Android SDK/NDK, Rust targets, cache.
  - Job build Android: clone/checkout upstream pada SHA `android/upstream.lock`, terapkan overlay `android/core/`, build `android/rust` untuk `aarch64-linux-android` dan `x86_64-linux-android` dengan path ke checkout upstream hasil overlay.
  - `./gradlew assembleRelease` atau `assembleDebug` sesuai konfigurasi signing dari repo porting.
  - Decode keystore dari GitHub Secrets, jangan pernah print isi/secret.
  - Upload APK arm64 sebagai artifact; bila rilis, upload ke GitHub Release private repo.
- [ ] Tambahkan dokumentasi cara checkout upstream, menerapkan overlay, build lokal, signing, dan instalasi APK di `android/docs` atau dokumen Android yang disepakati. Jangan bocorkan keystore/password.
- [ ] Jalankan seluruh matriks pengujian perangkat nyata di Section 11.
- [ ] Perbarui PRD jika ada acceptance criteria yang terbukti tidak mungkin; jangan diam-diam menurunkan scope.
- [ ] Hapus file sementara, cache, screenshot yang tidak perlu, dan directory QA sekali pakai.
- [ ] Periksa `git status`, `git diff`, dan daftar file sebelum commit.

### Dependencies / Blocker

- GitHub repo pribadi, secret signing (`KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS`, `KEY_PASSWORD`), dan runner dengan Android SDK/NDK.
- Nama secret dan konfigurasi Gradle aktual. `[PERLU VERIFIKASI REPO]` untuk nama secret yang disepakati.

### Exit Criteria / Gate

- Semua pemeriksaan desktop Fase 1 lolos di `main`.
- `cargo ndk` dan `./gradlew assembleDebug` lolos di CI.
- Workflow menghasilkan APK arm64 bertanda tangan yang bisa dipasang di perangkat.
- Seluruh checklist Section 11 lulus atau ada catatan blocker eksplisit yang disetujui pengguna.
- Tidak ada secret, keystore, data chat, atau screenshot pribadi di repo.

## 11. Verifikasi dan Uji Perangkat Nyata

Gunakan perangkat Android fisik untuk semua item berikut. Emulator hanya untuk smoke test UI/ABI x86_64. Siapkan dua perangkat atau satu perangkat + ponsel kedua untuk panggilan dan pesan.

### 11.1 Matriks Skenario

| ID | Area | Langkah | Hasil Diharapkan |
|---|---|---|---|
| T-01 | Pairing QR | Install APK, buka app, tambah akun, scan QR dari ponsel | Akun tertaut, chat muncul, tidak crash |
| T-02 | Isolasi multi-akun | Tambah akun kedua, kirim pesan ke masing-masing | Folder dan kunci terpisah, chat dan unread tidak tercampur |
| T-03 | Receipt | Buka chat akun A, biarkan akun B hidden menerima pesan | Hanya chat aktif yang dibaca; akun B tetap unread |
| T-04 | Kirim media | Kirim foto, video, dokumen, voice note, sticker, GIF | Semua sampai dan bisa dibuka di ponsel kedua |
| T-05 | Notifikasi balas | Terima pesan di background, balas dari notifikasi | Pesan terkirim ke chat/akun benar |
| T-06 | Anti-delete pesan | Aktifkan fitur, minta kontak hapus pesan untuk semua | Pesan tetap tampil lokal dengan penanda |
| T-07 | Anti-delete status | Aktifkan fitur, kontak hapus status | Status tetap tersedia dan bisa dilihat |
| T-08 | View-once | Kirim view-once, buka saat fitur aktif | Preview blur, buka berhasil, buka ulang berhasil, tanpa receipt ganda |
| T-09 | Status foto HD | Upload JPEG valid, cek di ponsel kedua | Dimensi dan ukuran byte sama; tanpa dialog encode |
| T-10 | Status video HD | Upload MP4 H.264/AAC valid | Resolusi/durasi/ukuran sesuai; tanpa transcode |
| T-11 | Status encode consent | Upload format tidak valid atau di atas batas | Peringatan muncul; batal tidak upload; setuju encode via Media3 |
| T-12 | Tanpa ffmpeg | Inspeksi APK/log | Tidak ada binary `ffmpeg`; tidak ada pemanggilan |
| T-13 | Backup sukses | Backup satu akun dan semua akun ke SAF | File `.zfbackup` terbentuk, progress selesai |
| T-14 | Restore password salah | Restore dengan password salah | Error, data live tidak berubah |
| T-15 | Restore file rusak | Restore file terpotong/rusak | Error, data live tidak berubah |
| T-16 | Restore valid | Restore backup valid | Data kembali, service restart, chat tampil |
| T-17 | Tanpa sisa | Periksa cache setelah backup/restore sukses/gagal | Tidak ada file sementara |
| T-18 | Panggilan suara | Panggil 1:1 dua arah, coba earpiece/speaker/BT | Suara jernih, routing benar, hangup bersih |
| T-19 | Panggilan video | Panggil video 1:1 dua arah | Video dan audio berjalan, kontrol kamera/mute/speaker berfungsi |
| T-20 | Grup dan call link | Buat panggilan grup dan join call link | Semua peserta tersambung, UI roster benar |
| T-21 | HD 60 fps | Jalankan di perangkat yang mendukung 60 fps | Log memilih 60 fps dan resolusi tertinggi; fps aktual terukur |
| T-22 | HD 30 fps | Jalankan di kamera tanpa 60 fps | Log memilih 30 fps; resolusi tertinggi sesuai dukungan |
| T-23 | Degradasi adaptif | Ganggu jaringan/panaskan perangkat/kurangi cahaya | Resolusi/fps turun dan tercatat; tidak crash; panggilan tetap jalan |
| T-24 | Data Saver | Aktifkan Data Saver lalu panggil suara dan video | Audio 64 kbps; video bitrate/resolusi turun 50%; log sesuai |
| T-25 | Noise suppression | Panggil di ruang bising; toggle NS on/off | On meredam noise; off melewati NS; AEC3 tetap jalan; tidak echo |
| T-26 | Layar mati | Terima pesan dan panggilan saat layar mati/terkunci | Notifikasi dan layar panggilan penuh muncul; balas/jawab berfungsi |
| T-27 | Background/doze | Biarkan app background, aktifkan doze | Tetap menerima pesan/panggilan; battery exemption berfungsi |
| T-28 | Jaringan | Mode pesawat lalu kembali; pindah Wi-Fi/seluler | Reconnect otomatis tanpa buka ulang |
| T-29 | Reboot | Reboot perangkat | Service dan akun autostart; pesan masuk diterima |
| T-30 | Izin | Tolak notifikasi/mikrofon/kamera/BT lalu coba fitur | Pesan penolakan jelas, tidak crash, bisa beri izin ulang |
| T-31 | ABI emulator | Jalankan di emulator x86_64 | Library termuat, smoke test UI lolos |
| T-32 | Rotasi/resize | Putar layar dan ubah ukuran window | State composer/chat bertahan, tidak crash |

### 11.2 Alat Ukur

- fps dan resolusi: log panggilan + capture stats encoder; bandingkan dengan target log.
- bitrate audio: `whatsapp-rust` stats atau `call_diag` heartbeat; catat 64 kbps vs default.
- bitrate/resolusi video: stats encoder dan RTCP; bandingkan normal vs Data Saver.
- noise suppression: rekam mikrofon di ruang bising pada mode on/off pakai `ZAPFAST_CALL_AUDIO_DUMP` hanya di debug build; jangan commit rekaman.
- status HD: hash file, ukuran byte, dan dimensi di ponsel penerima; bukan hanya tampilan visual.
- backup: periksa isi folder cache sebelum/sesudah; coba restore tanpa jaringan.
- koneksi: catat log reconnect tanpa isi pesan atau nomor telepon.

## 12. Strategi CI/CD GitHub Actions

### Trigger dan Branch

- Push ke `main`: jalankan seluruh check dan build APK signed arm64, unggah artifact.
- `workflow_dispatch`: build manual dan opsi release.
- Push ke `dev`: boleh menjalankan check/build unsigned atau debug bila ingin umpan balik, tetapi artifact rilis hanya dari `main`.
- Pull request dari `dev` ke `main`: jalankan check tanpa signing release.

### Job

Semua job yang menjalankan pemeriksaan Rust atau build Android harus checkout upstream pada SHA `android/upstream.lock` terlebih dahulu, di direktori kerja di luar source tree repo porting (misalnya `../zapfast-plus-core` atau direktori runner temp), lalu menyalin overlay `android/core/` ke root checkout upstream sebelum menjalankan perintah.

1. `rust-checks`: checkout repo porting, clone upstream dan checkout SHA `android/upstream.lock`, terapkan overlay `android/core/`, toolchain, cache Cargo, jalankan enam perintah desktop checks dari checkout upstream.
2. `android-build`:
   - checkout repo porting, clone upstream dan checkout SHA `android/upstream.lock`, terapkan overlay `android/core/`.
   - setup JDK, Android SDK, NDK, Rust targets.
   - `cargo ndk` untuk `arm64-v8a` (wajib) dan `x86_64` (opsional CI, wajib lokal/diuji) dengan crate `android/rust` yang merujuk checkout upstream hasil overlay.
   - decode keystore release dari secret ke runner temp lalu hapus setelah build.
   - `./gradlew assembleRelease` (atau `assembleDebug` untuk workflow non-release) dari `android/`.
   - verifikasi APK dengan `apksigner verify`.
   - upload artifact APK dan mapping/checksum bila ada.
3. `release` (opsional, hanya tag/release pribadi yang diminta):
   - buat GitHub Release di repo pribadi.
   - lampirkan APK arm64 dan checksum.
   - jangan membuat updater desktop atau publikasi marketplace.

### Secrets

- `ANDROID_KEYSTORE_BASE64`
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

Nama secret final `[PERLU VERIFIKASI REPO]` dan didokumentasikan untuk pemilik repo. Secret tidak boleh ditulis ke log atau commit.

### Aturan Repo dan Upstream

- Repo pribadi: `origin` = `https://github.com/yuutaa7x/zapfast-plus-android.git`.
- Upstream kode: `https://github.com/lucasapolinarioo/zapfast-plus.git`; SHA commit yang dipakai dicatat di `android/upstream.lock`. Checkout lokal berada di `../zapfast-plus-core` dan tidak di-commit. Remote `upstream` di repo porting bersifat opsional dan hanya untuk fetch referensi; CI tetap clone URL upstream lalu checkout SHA lock.
- Sinkronisasi upstream: ganti SHA di `android/upstream.lock`, checkout upstream baru di `../zapfast-plus-core`, terapkan ulang overlay `android/core/`, jalankan semua pemeriksaan, lalu sesuaikan overlay di `dev`. Jangan merge riwayat upstream ke repo porting; repo ini hanya berisi lapisan porting dan dokumen.
- Jangan menimpa file upstream di checkout lokal tanpa menyalin perubahannya ke overlay `android/core/`; source kebenaran perubahan core Android adalah file overlay di repo porting.
- Jangan force-push ke `main` atau `dev`.
- Push, merge `dev` ke `main`, dan pembuatan rilis hanya setelah pemeriksaan lokal dan persetujuan pengguna.
