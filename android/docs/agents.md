# Panduan Kerja AI Coding Agent: ZapFast Plus Android

File ini adalah panduan khusus pekerjaan Android di `android/docs/agents.md`. Repo porting memakai layout overlay: source core upstream tidak di-commit, SHA upstream dipin di `android/upstream.lock`, checkout upstream lokal berada di `../zapfast-plus-core`, dan perubahan core Android disimpan di `android/core/` lalu diterapkan ke checkout upstream sebelum build atau test. Aturan upstream `../zapfast-plus-core/AGENTS.md` tetap berlaku untuk core dan tidak boleh ditimpa atau dihapus; jangan menyalin file itu ke repo porting. Di Windows filesystem tidak membedakan huruf besar/kecil, sehingga nama `android/docs/agents.md` tetap lowercase dan file `AGENTS.md` tidak boleh dibuat di root repo porting. Semua pekerjaan Android mengikuti dokumen ini, `android/docs/prd.md`, `android/docs/roadmap.md`, dan `android-port.md` sumber.

## 1. Konteks Proyek dan Arsitektur

ZapFast Plus adalah client WhatsApp native pribadi dengan core Rust `zapfast-plus`, UI desktop egui, dan library protokol `whatsapp-rust`. Port Android menambahkan aplikasi Kotlin + Jetpack Compose native yang memakai core Rust lewat cdylib UniFFI/JNI.

```text
android/app (Kotlin + Jetpack Compose + Android SDK/Media3/CameraX/SAF)
      |
      v  UniFFI generated bindings + JNI
android/rust (crate cdylib: libzapfast_android.so, API FFI/DTO)
      |
      v  path ke checkout upstream hasil overlay
../zapfast-plus-core (di luar repo porting; checkout pada SHA android/upstream.lock)
      ^
      | diterapkan dari android/core/ (overlay path relatif root upstream)
      |
      +-- src/mobile/ (controller runtime mobile, DTO, pemetaan event, abstraksi platform)
      +-- src/ dkk (core zapfast-plus: whatsapp-rust, gb.rs, backend, archive, calls, call_audio, video_rate, camera)
```

Prinsip:

- Rust adalah sumber kebenaran untuk protokol, worker, archive, backup, fitur GB, panggilan, dan state.
- Kotlin/Compose hanya UI, lifecycle Android, izin, notifikasi, audio/video platform, storage, dan routing ke bridge.
- Android dan desktop berbagi core upstream sebanyak mungkin. Jangan menyalin logika worker ke Kotlin.
- Source core upstream tetap di checkout `../zapfast-plus-core` di luar repo porting; repo porting hanya berisi lapisan porting di `android/` (termasuk `android/core/`) dan CI di `.github/workflows/`.
- Fitur desktop aktif secara default lewat fitur Cargo `desktop`. Build Android memakai `--no-default-features --features android`.
- Target akhir adalah satu aplikasi lengkap sesuai `prd.md`, bukan versi demo.

## 2. Hard Rules dan Batasan Wajib

### 2.1 Batas Perubahan dan Dependensi

- **Jangan sentuh file sensitif/data pengguna.** Jangan pernah membaca chat, isi pesan, kontak, atau data pribadi dari `archive.db`, log, atau backup, walaupun read-only. Hanya schema, nama kolom, dan jumlah baris yang boleh diperiksa untuk diagnosis. Untuk data pengguna, berikan query/perintah kepada pengguna dan minta hasilnya.
- **Minimalkan perubahan file bersama.** Perubahan `Cargo.toml`, `src/lib.rs`, `src/paths.rs`, `src/settings.rs`, dan file core lain di checkout upstream hanya disimpan di overlay `android/core/` dengan path relatif yang sama, dan hanya sebesar yang diperlukan untuk gating `cfg` atau abstraksi platform.
- **Jangan menyalin atau meng-commit source upstream.** Source core hanya hidup di checkout `../zapfast-plus-core` yang berada di luar repo porting. Files yang di-commit di repo porting hanya overlay `android/core/`, kode Android di `android/`, CI di `.github/workflows/`, dan dokumen.
- **Kode baru ditempatkan di lokasi Android.** Kode baru sebisa mungkin di overlay `android/core/src/mobile/`, `android/rust/`, dan `android/app/`. Jangan menaruh kode Android di `src/ui/`, `src/app.rs`, atau modul desktop.
- **Jangan menambah dependensi tanpa kebutuhan jelas.** Jangan menambah crate atau library Android untuk fitur yang bisa diselesaikan dengan core, std, Android SDK, atau dependensi existing. Dependensi baru mengikuti aturan sumber dependensi di `../zapfast-plus-core/AGENTS.md`: hanya registry atau repo yang dikontrol maintainer (`github.com/crmne/`, `github.com/oxidezap/whatsapp-rust`, repo sendiri) dan perubahan dependensi butuh persetujuan maintainer.
- **Jangan menyalin source dependensi ke repo.** Untuk perbaikan upstream, gunakan patch/fork yang disetujui sesuai aturan `../zapfast-plus-core/AGENTS.md` dan ajukan perubahan ke upstream.
- **Jangan menambah setting baru per preferensi.** Fitur hanya punya setting yang diminta plan (misalnya toggle GB, HD Video Call, noise suppression, Data Saver). Setting yang diminta harus tersedia dan tersimpan di mekanisme existing.

### 2.2 Larangan Teknis Keras

- **Dilarang memakai `egui::*`, `fastframe_shell::Waker`, `rfd`, `ffmpeg`, atau updater `fastframe-update` pada target Android.** Tidak boleh ada modul desktop yang ikut terkompilasi di `--no-default-features --features android`.
- **Dilarang membuat fallback plaintext** untuk SQLCipher, kunci akun, Keystore, atau media terenkripsi. Jika kunci tidak ada, gagal dibuka, perangkat terkunci, atau Keystore error, hentikan dengan error aman. Jangan membuat archive baru sementara untuk dilewati.
- **Dilarang melakukan re-encode/kompresi diam-diam** pada upload status HD tanpa persetujuan eksplisit pengguna. Satu opsi HD saja; tidak ada mode Tinggi/Asli. File valid dikirim byte asli. Jika encode diperlukan, tampilkan peringatan dan dialog persetujuan; batal berarti tidak ada upload/encode. Di Android, encode ulang hanya Media3 Transformer/MediaCodec, tanpa `ffmpeg`.
- **Dilarang membocorkan tipe egui atau path internal desktop lewat FFI.** Semua yang menyeberang batas Rust-Kotlin wajib DTO UniFFI stabil. Jangan ekspor `egui::Context`, `Waker`, `egui::Viewport`, path absolut mesin, atau tipe internal desktop.
- **Dilarang menimpa data live saat restore `.zfbackup`** sebelum staging dan validasi berhasil. Password salah, file rusak, atau validasi gagal harus meninggalkan data live tidak berubah. Hentikan worker/backend terkait sebelum swap, lalu start ulang setelah selesai.
- **Dilarang mengirim read receipt untuk akun/chat yang tidak sedang terbuka.** Event dari akun hidden hanya update state/notifikasi akun itu. Jangan menandai dibaca karena notifikasi diklik saat terkunci atau karena event masuk.
- **Dilarang mengirim pesan otomatis, membalas otomatis, atau membuat fitur automation/API/MCP/scripting.** Aplikasi ini hanya untuk manusia membaca dan menulis chat sendiri. `zapfast <number>` atau klik link hanya membuka chat, bukan mengirim.
- **Dilarang menambah fitur di luar scope.** Non-goals: Play Store/F-Droid, translator, browser internal, auto-reply, scheduled messages, sticker maker, custom theme catalog, app lock, tray/dock/desktop updater. Jangan menambah UI atau fitur yang tidak diminta plan.
- **Dilarang mencampur data/akun.** Setiap file, cache, kunci, dan notifikasi harus terikat pada `AccountId`. `ChatId` hanya unik di dalam satu akun. Jangan block UI atau state global yang tidak tahu akun.
- **Dilarang mengirim media besar lewat FFI sebagai JSON/byte array raksasa.** Gunakan path/stream/URI yang aman atau mekanisme file yang ditetapkan DTO.
- **Dilarang melanggar perintah verifikasi.** Jangan melemahkan lint, menghapus test, atau menambah `allow` tanpa alasan klarifikasi yang menjelaskan kenapa aturan tidak berlaku.

### 2.3 Aturan Privasi dan Logging

- Jangan log isi pesan, nomor telepon, kunci, QR payload, token, path pribadi, atau isi backup pada level yang dikirim bersama laporan bug. Ikuti redaksi existing.
- Screenshot, rekaman, dan capture untuk review memakai data sintetis/demo dan diletakkan di PR/issue, bukan di-commit ke repo. Jangan pernah memakai chat asli.
- Jangan meng-commit keystore, file `.jks`, password, secret, cache, `target/`, atau file build.

## 3. Peta File dan Konvensi Abstraksi

### 3.1 Lokasi File Utama

Path `Cargo.toml`, `src/...`, dan path root upstream lain di tabel ini adalah path di checkout upstream `../zapfast-plus-core`. Perubahan Android untuk path tersebut disimpan di path relatif yang sama di bawah `android/core/`, lalu diterapkan ke checkout upstream sebelum build/test.

| Path | Peran |
|---|---|
| `android/upstream.lock` | SHA commit upstream `zapfast-plus` yang dipakai lokal dan CI; source upstream tidak di-commit |
| `android/core/` | Overlay core Rust; isi mencerminkan path relatif root upstream dan disalin ke `../zapfast-plus-core` sebelum build/test |
| `../zapfast-plus-core/` | Checkout upstream lokal pada SHA lock, di luar repo porting; working copy, bukan source yang di-commit ke repo porting |
| `Cargo.toml` | Fitur `desktop` (default) dan `android` lewat overlay `android/core/Cargo.toml`; gating dependensi desktop seminimal mungkin |
| `src/lib.rs` | Deklarasi modul; bungkus modul desktop dengan `cfg(feature = "desktop")` atau `cfg(not(feature = "android"))` |
| `src/mobile/` | Controller runtime mobile, DTO Rust, pemetaan event, abstraksi platform baru |
| `src/gb.rs` | Logika fitur GB existing; jangan duplikasi di Kotlin |
| `src/backend.rs` | `Command`, `Event`, `Backend`, worker runtime |
| `src/backend/worker/` | Worker per akun: pesan, media, status, backup (`backup.rs`), panggilan |
| `src/archive/` | Archive SQLCipher, `backup.rs`, setting, metadata GB |
| `src/archive/backup.rs` | Format dan validasi `.zfbackup`, staging restore |
| `src/settings.rs` | Setting existing; perluas seminimal mungkin untuk opsi Android yang disetujui |
| `src/paths.rs` | Layout state/cache; abstraksi path mobile harus setara |
| `src/calls.rs` | State machine panggilan existing; jangan reimplement di Kotlin |
| `src/call_audio/` | `chain.rs` (AEC3/NS/AGC), `echo.rs`, `dump.rs` |
| `src/video_rate.rs` | Adaptive bitrate/fps video existing; dipakai/diadaptasi untuk 30/60 fps |
| `src/camera.rs` | Capture kamera desktop; Android memakai implementasi platform sendiri di belakang abstraksi |
| `src/theme.rs`, `src/ui/` | Hanya desktop; jangan dipakai Android |
| `android/rust/` | Crate cdylib UniFFI/JNI (`libzapfast_android.so`) |
| `android/app/` | Aplikasi Kotlin + Compose, manifest, service, receiver, resource ID/EN |
| `android/docs/` | PRD, roadmap, panduan agent Android |
| `android/app/src/main/res/values/` | String default Indonesia; `values-en/` untuk Inggris (atau sebaliknya sesuai default Android) |

### 3.2 Abstraksi Platform

Tempatkan antarmuka platform di overlay `android/core/src/mobile/` (menjadi `src/mobile/` setelah diterapkan ke checkout upstream) atau modul platform khusus, lalu implementasi `cfg`:

- `cfg(feature = "desktop")`: implementasi existing desktop (keyring, path desktop, audio desktop).
- `cfg(feature = "android")`: implementasi Android lewat callback/JNI atau modul Kotlin.
- Jangan memakai `#[cfg(not(feature = "android"))]` untuk logika yang seharusnya juga berlaku di mobile non-Android. Tentukan default fitur `desktop` dengan jelas.

Abstraksi minimal yang dibutuhkan:

- **SecretStore**: enkripsi/dekripsi kunci SQLCipher per akun. Android: Android Keystore AES-GCM. Gagal = error, bukan plaintext.
- **AppDirectories**: `state/accounts/<id>/`, `cache/accounts/<id>/`; file temporary restore/backup harus dilacak dan dibersihkan.
- **MediaEncoder/Decoder**: Android memakai Media3 Transformer/MediaCodec dan ExoPlayer; fallback openh264 Rust bila encoder hardware video tidak tersedia. Jangan membawa `ffmpeg`.
- **AudioIo**: Android memakai AudioRecord/AudioTrack atau Oboe/AAudio, mono 16 kHz `MODE_IN_COMMUNICATION`, routing earpiece/speaker/Bluetooth.
- **VideoCapture**: Android memakai Camera2/CameraX; hasil YUV420 dan timestamp capture masuk ke pipeline timing core.
- **PlatformEvents**: callback/wake ke worker Android; jangan bawa `Waker` egui.

### 3.3 Konvensi DTO dan FFI

- DTO didefinisikan di Rust dengan tipe publik UniFFI aman: `String`, `u64`, `i64`, `bool`, `Vec<Dto>`, `Option<Dto>`, enum sederhana. Hindari tipe internal crate.
- Semua event dan command lintas akun membawa `account_id`.
- Beri nama DTO sesuai domain: `AccountId` sebagai string stabil, `MessageView`, `ChatSummary`, `MediaRef` (path/URI lokal yang diizinkan), `CallView`, `BackupProgress`, `AppError`.
- Error FFI harus menjadi error terstruktur dengan kode dan pesan aman. Jangan masukkan path internal, nomor telepon, isi pesan, atau secret.
- Operasi berat (backup, restore, decode, download) tidak boleh memblokir UI thread. Jalankan di worker Rust/tokio atau thread IO Android.
- Jangan mengubah DTO tanpa memperbarui binding, Kotlin, dan test terkait.

### 3.4 Konvensi Compose dan Resource

- Patuhi anatomi WhatsApp/ZapFast desktop: bubble, header, composer, media viewer, status, dialog. Jangan desain ulang dengan komponen generik yang tidak sesuai.
- Material 3 dipakai secukupnya untuk aksesibilitas dan input; warna, tipografi, radius, ikon mengikuti palet ZapFast.
- Layout responsif terhadap rotasi, ukuran window, dan inset sistem.
- Semua string UI baru masuk resource string, bukan hardcode. Minimal locale Indonesia dan Inggris.
- Ikon dan komponen bersama diletakkan di package UI yang jelas; jangan duplikasi komponen bubble/composer di banyak layar.

### 3.5 Konvensi Service dan Notifikasi

- Satu foreground service untuk semua akun: tipe `specialUse`, plus `microphone`/`camera` hanya selama panggilan terkait membutuhkan.
- Notifikasi pesan memakai channel terpisah, `MessagingStyle`, tag per akun/chat, `PendingIntent` dengan extras `accountId` dan `chatId`.
- Notifikasi panggilan memakai `CallStyle` dengan aksi jawab/tolak dan `fullScreenIntent` saat layar terkunci.
- Setiap `PendingIntent` harus membawa `AccountId`; jangan memakai request code global yang bisa tertimpa akun lain.
- Service harus melepas tipe foreground panggilan dan notifikasi panggilan setelah panggilan berakhir.

### 3.6 Konvensi Keamanan Data

- Kunci archive per akun disimpan terenkripsi di Android Keystore. Jangan pernah menulis kunci mentah ke SharedPreferences, file, log, atau database.
- Alias Keystore harus terikat pada `AccountId` dan tidak dibuat ulang otomatis tanpa membuka akses ke archive yang tidak cocok.
- Hapus akun: hentikan backend, hapus folder akun, hapus alias/key material Keystore akun. Jangan pernah menghapus folder akun lain.
- Staging restore harus berada di direktori milik aplikasi dengan izin terbatas dan dihapus di semua jalur selesai/gagal.

## 4. Workflow Eksekusi

1. Baca aturan upstream `../zapfast-plus-core/AGENTS.md` (jika checkout tersedia), `android/docs/prd.md`, `android/docs/roadmap.md`, dan bagian kode terkait di checkout upstream sebelum mengubah apa pun.
2. Tentukan fase roadmap dan task kecil yang dikerjakan. Jangan mengerjakan fitur di luar task.
3. Periksa branch aktif dan status Git. Bekerja di `dev`; jangan commit ke `main`.
4. Pastikan checkout upstream berada di `../zapfast-plus-core` pada SHA `android/upstream.lock` dan overlay `android/core/` sudah diterapkan sebelum build atau test. Dari root repo porting jalankan `powershell -NoProfile -ExecutionPolicy Bypass -File android/scripts/sync-core.ps1` (Windows) atau `pwsh -NoProfile -File android/scripts/sync-core.ps1` (Linux/CI); skrip memeriksa SHA checkout terhadap lock sebelum menyalin overlay. Untuk perubahan core, edit overlay di `android/core/` lalu terapkan ulang ke checkout upstream; jangan biarkan perubahan hanya ada di checkout lokal.
5. Untuk fungsi/perilaku yang diubah, grep semua caller dan test di checkout upstream setelah overlay, lalu buat perubahan terkecil yang lengkap termasuk caller, test, fixture, resource, dan manifest bila diperlukan.
6. Tandai informasi API yang belum pasti sebagai `[PERLU VERIFIKASI REPO]` dan cek ke kode/upstream; jangan menebak signature.
7. Jalankan unit test dan check relevan sedini mungkin. Jangan menunggu akhir fitur untuk mengetahui build rusak. Periksa juga bahwa checkout bersih pada SHA lock + overlay dapat direproduksi.
8. Commit perubahan kecil secara terpisah dengan Conventional Commits. Tampilkan bukti branch/log. Tanyakan dulu sebelum push atau merge ke `main`.
9. Hapus file sementara/QA setelah hasil dicatat. Jangan `cargo clean` untuk menghemat ruang; ikuti aturan disk `../zapfast-plus-core/AGENTS.md`.

## 5. Perintah Verifikasi Standar

### 5.1 Pemeriksaan Rust Desktop (Wajib)

Jalankan dari checkout upstream `../zapfast-plus-core` setelah overlay `android/core/` diterapkan. Di PowerShell Windows, atur `RUSTDOCFLAGS` dengan sintaks PowerShell.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo test --locked --all-targets --all-features
RUSTDOCFLAGS='-D warnings' cargo doc --locked --all-features --no-deps
```

Padanan PowerShell untuk baris terakhir:

```powershell
$env:RUSTDOCFLAGS='-D warnings'; cargo doc --locked --all-features --no-deps
```

Semua harus lolos sebelum task Android ditandai selesai, karena perubahan gating dapat merusak desktop. Setelah lolos, pastikan perubahan yang sama sudah ada di `android/core/` dan bisa direproduksi dari checkout bersih pada SHA `android/upstream.lock` + overlay.

### 5.2 Pemeriksaan Android

Prasyarat: checkout `../zapfast-plus-core` pada SHA `android/upstream.lock` dengan overlay `android/core/` sudah diterapkan. Jalankan sinkronisasi dari root repo porting:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File android/scripts/sync-core.ps1
```

Di Linux/CI gunakan `pwsh -NoProfile -File android/scripts/sync-core.ps1`; untuk checkout di lokasi lain tambahkan `-CoreDir <path>`. `-SkipLockCheck` hanya untuk uji lokal, bukan build normal.

Pastikan shell aktif memakai JDK 21 (`JAVA_HOME`), Android SDK (`ANDROID_HOME`), dan NDK (`ANDROID_NDK_HOME`, misalnya `C:\Android\Sdk\ndk\27.2.12479018`). Di Windows, environment User/Machine yang baru diset terlihat di shell baru; shell lama harus di-set ulang.

Perintah build crate `android/rust` yang sudah terverifikasi untuk skeleton UniFFI minimal (jalankan dari `android/rust`; `cargo ndk` 4.1.2 membaca manifest dari cwd dan gagal dengan `--manifest-path`):

```sh
cd android/rust
cargo ndk -t arm64-v8a -t x86_64 -o target/jniLibs build --release
```

Setelah `android/rust` merujuk checkout upstream hasil overlay, path dependency dan flag fitur core (`--no-default-features --features android`) ditambahkan dan diverifikasi ulang. Output final untuk aplikasi diarahkan ke `android/app/src/main/jniLibs` saat project Gradle ada.

- Verifikasi build Android tanpa fitur desktop tidak menarik crate `eframe`, `egui`, `rfd`, `fastframe-update`, atau `ffmpeg`.
- Emulator x86_64 dan perangkat arm64 harus bisa memuat library.

Build Gradle:

```sh
cd android
./gradlew assembleDebug
```

Di Windows gunakan `.\gradlew.bat assembleDebug` dari `android/`. Untuk release lokal, `assembleRelease` memerlukan signing config yang tidak boleh memuat secret hardcoded.

`libzapfast_android.so` membutuhkan `libc++_shared.so`. File itu harus disalin dari NDK `27.2.12479018` ke folder `jniLibs` sebelum `assembleDebug`. Kedua file `.so` tidak di-commit karena `android/app/src/main/jniLibs/` di-ignore. Untuk checkout bersih, jalankan dari root repo porting:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File android/scripts/copy-libcxx.ps1
```

Di Linux/CI gunakan `pwsh -NoProfile -File android/scripts/copy-libcxx.ps1`; tambahkan `-NdkDir <path>` bila `ANDROID_NDK_HOME` tidak diset. Skrip menyalin file berikut:

- `toolchains/llvm/prebuilt/<host>/sysroot/usr/lib/aarch64-linux-android/libc++_shared.so` -> `android/app/src/main/jniLibs/arm64-v8a/libc++_shared.so`
- `toolchains/llvm/prebuilt/<host>/sysroot/usr/lib/arm-linux-androideabi/libc++_shared.so` -> `android/app/src/main/jniLibs/armeabi-v7a/libc++_shared.so`

### 5.3 Checklist Sebelum Menandai Task Selesai

- [ ] Perubahan sesuai task dan hanya menyentuh file yang perlu.
- [ ] Tidak ada modul desktop/egui/rfd/ffmpeg/fastframe-update yang ikut terkompilasi di Android.
- [ ] Tidak ada fallback plaintext, tidak ada re-encode diam-diam, tidak ada overwrite restore sebelum validasi.
- [ ] Receipt baca hanya untuk akun/chat aktif yang dibuka.
- [ ] Test baru sesuai perilaku yang berubah, termasuk edge case isolasi akun/password salah/file rusak/toggle panggilan.
- [ ] Pemeriksaan Rust desktop Section 5.1 lolos dari checkout upstream setelah overlay diterapkan.
- [ ] Clean checkout pada SHA `android/upstream.lock` + overlay `android/core/` lolos; repo porting tidak memuat source upstream di luar `android/`.
- [ ] Build `cargo ndk` dan `./gradlew assembleDebug` lolos bila menyentuh area Android.
- [ ] Uji perangkat nyata untuk fitur yang berubah dijalankan dan dicatat; jangan mengklaim lolos jika hanya dikompilasi.
- [ ] Tidak ada secret, keystore, cache, target, screenshot pribadi, data chat, atau source upstream yang ikut ter-commit.
- [ ] Commit terpisah dibuat dan pesan commit sesuai perubahan.
- [ ] `git status`, `git diff`, `git branch -a`, dan `git log -n <N> --oneline` sudah ditampilkan.

## 6. Aturan Sinkronisasi Upstream

- `origin` harus menunjuk repo pribadi `https://github.com/yuutaa7x/zapfast-plus-android.git`. Repo porting tidak menyimpan riwayat atau source core upstream.
- SHA upstream `https://github.com/lucasapolinarioo/zapfast-plus.git` dicatat di `android/upstream.lock`; checkout upstream lokal berada di `../zapfast-plus-core` pada SHA itu. Remote `upstream` di repo porting opsional, hanya untuk fetch referensi, bukan tempat merge; CI selalu clone URL upstream lalu checkout SHA lock.
- Untuk mengambil update upstream: tentukan SHA baru, ganti isi `android/upstream.lock`, checkout SHA baru di `../zapfast-plus-core`, terapkan ulang `android/core/`, jalankan semua check desktop dan Android, lalu sesuaikan overlay di `dev`. Jangan merge riwayat upstream ke repo porting; jangan pernah force-push.
- Selesaikan penyesuaian dengan menjaga perilaku desktop upstream dan menempatkan adaptasi Android di overlay `android/core/src/mobile/`, `android/core/src/...`, `android/rust/`, atau `android/app/`. Source kebenaran perubahan core Android adalah file overlay di repo porting, bukan working copy `../zapfast-plus-core`.
- Perubahan pada `Cargo.toml` dan `src/lib.rs` di overlay harus sesedikit mungkin agar drift upstream kecil. Tambahkan kode baru di file terpisah dan referensikan dari wiring minimal.
- Jika upstream mengubah `Command`/`Event`/DTO core, perbarui mapping di overlay `android/core/src/mobile/` dan test; jangan menyalin logika baru ke Kotlin.
- Jika API `whatsapp-rust` yang dibutuhkan belum ada (misalnya bitrate 64 kbps atau batas fps), ikuti aturan dependensi `../zapfast-plus-core/AGENTS.md`: ajukan patch upstream atau gunakan fork yang disetujui maintainer. Jangan mengedit source crate di `~/.cargo` atau menyalinnya ke repo.

## 7. Aturan Git, Branch, Commit, dan Remote

### 7.1 Remote

- Repo pribadi pengguna: `origin` -> `https://github.com/yuutaa7x/zapfast-plus-android.git`.
- Upstream source: `https://github.com/lucasapolinarioo/zapfast-plus.git`; SHA yang dipakai dibaca dari `android/upstream.lock`. Remote `upstream` di repo porting opsional untuk fetch referensi, read-only, dan bukan untuk merge/push source upstream.
- Selalu cek `git remote -v` sebelum memberi instruksi push. Jika `origin` masih ke upstream, rename upstream menjadi `upstream` lalu tambahkan `origin` pribadi. Jangan pernah push atau merge ke remote upstream.
- Jangan pernah menambahkan remote yang tidak diminta atau menimpa remote upstream.

### 7.2 Branch

- Hanya dua branch kerja utama: `main` dan `dev`.
- `main`: branch stabil/siap rilis APK. Hanya menerima integrasi dari `dev` setelah seluruh check dan verifikasi lolos atau atas persetujuan eksplisit pengguna. Jangan commit eksperimen langsung ke `main`.
- `dev`: branch pengembangan aktif. Semua perubahan fitur, perbaikan, dokumentasi, dan eksperimen dikerjakan serta di-commit di `dev`.
- Jika `main` atau `dev` belum ada, buat keduanya dari posisi repo yang tepat lalu aktifkan `dev` untuk bekerja.
- Jangan membuat branch tambahan kecuali pengguna memintanya.
- Jaga riwayat linear: hindari merge commit; integrasikan `dev` ke `main` dengan fast-forward/rebase yang disetujui bila memungkinkan. Repo porting tidak pernah merge riwayat upstream; update upstream lewat SHA di `android/upstream.lock`.

### 7.3 Commit

- **Wajib commit setiap perubahan sekecil apa pun** (typo, config, satu fungsi/modul, dokumen, resource, test) agar seluruh riwayat tercatat.
- Jangan menumpuk banyak perubahan berbeda dalam satu commit besar. Satu topik satu commit.
- Sebelum commit: cek `git status` dan `git diff`; pastikan tidak ada file sementara, cache, build output, screenshot pribadi, keystore, secret, atau data chat yang ter-stage.
- Format pesan Conventional Commits, ringkas dan jelas:
  - `docs: add android prd.md`
  - `feat(android): setup uniffi cdylib crate`
  - `fix(gb): prevent silent status re-encode`
  - `feat(call): add runtime noise suppression toggle`
- Setelah commit, tampilkan `git branch -a` dan `git log -n <N> --oneline`.
- **Tanyakan dulu sebelum `git push -u origin main dev`**, sebelum push branch apa pun, dan sebelum merge `dev` ke `main`.
- Jangan pernah force-push ke `main` atau `dev`. Jangan rewrite published history tanpa persetujuan eksplisit dan guard yang tepat.

### 7.4 Alur Kerja Harian

```text
1. git remote -v; git branch -a; git status
2. Pastikan aktif di dev (buat main/dev jika belum ada)
3. Kerjakan satu perubahan kecil
4. Jalankan check relevan (+ desktop checks untuk perubahan Rust bersama)
5. git status; git diff --check
6. git add <file terkait>; git commit -m "type(scope): intent"
7. Tampilkan branch -a dan log -n 5 --oneline
8. Minta persetujuan sebelum push atau merge ke main
```

## 8. Hal yang Harus Ditanyakan ke Pengguna

Tanyakan sebelum melakukan hal berikut:

- menambah atau mengubah setting produk;
- menambah dependensi baru atau fork;
- mengubah scope di luar PRD;
- mengubah format `.zfbackup` atau perilaku worker upstream;
- push ke remote, merge `dev` ke `main`, membuat tag/release, atau rewrite history;
- menghapus file yang tidak jelas asalnya;
- memasang data demo dengan isi yang bisa disalahartikan sebagai data asli.

## 8.1 Workaround Build Windows

OpenSSL vendored (`rusqlite`/`bundled-sqlcipher-vendored-openssl`) membutuhkan Perl yang lengkap. Perl bawaan Git Bash tidak punya modul seperti `Locale::Maketext::Simple`, `Params::Check`, `ExtUtils::MakeMaker`, dan `Pod::Usage`; build akan gagal di `openssl-src`/`openssl-sys`.

- **Desktop check (`cargo check --locked`)**: pakai Strawberry Perl portable. Ekstrak `strawberry-perl-5.42.3.2-64bit-portable.zip` ke `%LOCALAPPDATA%\zf-tools\strawberry-p`, lalu jalankan dari `../zapfast-plus-core` dengan Perl di depan `PATH`:

  ```sh
  export PATH="$LOCALAPPDATA/zf-tools/strawberry-p/perl/bin:$LOCALAPPDATA/zf-tools/strawberry-p/c/bin:$PATH"
  cargo +1.98.0-x86_64-pc-windows-msvc check --locked
  ```

  Upstream mem-pin Rust `1.98.0` lewat `rust-toolchain.toml`. Di mesin Windows ini toolchain `1.98.0-x86_64-pc-windows-gnu` tidak punya target Android; pakai `RUSTUP_TOOLCHAIN=1.98.0-x86_64-pc-windows-msvc` (sudah ditambah target `aarch64-linux-android` dan `x86_64-linux-android`).

- **Cross-compile Android (`cargo ndk`)**: `openssl-src` untuk target silang Android menolak Perl native Windows (`This perl implementation doesn't produce Unix like paths`). Gunakan Perl Git Bash (`/usr/bin/perl`) dengan modul pure-Perl dari Strawberry Perl di `PERL5LIB` (minimal `Locale/Maketext`, `Params/Check.pm`, `ExtUtils`, `Pod`) dan `make.exe` hasil salinan `mingw32-make.exe` di depan `PATH`. Contoh dari `../zapfast-plus-core`:

  ```sh
  export ANDROID_HOME='C:\Android\Sdk'
  export ANDROID_NDK_HOME='C:\Android\Sdk\ndk\27.2.12479018'
  export RUSTUP_TOOLCHAIN=1.98.0-x86_64-pc-windows-msvc
  export MSYS2_ENV_CONV_EXCL=PERL5LIB
  export PERL5LIB=/tmp/zf-perl
  export PATH="/tmp/zf-bin:$PATH"
  cargo ndk -t arm64-v8a build --locked --no-default-features --features android --lib
  ```

  `PERL5LIB` harus memakai pemisah `:` dan bukan path berhuruf drive (`C:/...`), karena Perl Git Bash memecah nilai pada `:`. Build Android di Linux/CI tidak membutuhkan workaround ini.

## 9. Rujukan Cepat

- Scope produk dan acceptance criteria: `android/docs/prd.md`
- Urutan fase, dependensi, gate, dan CI/CD: `android/docs/roadmap.md`
- Aturan repo upstream, arsitektur desktop, privasi, dependensi, rilis: `../zapfast-plus-core/AGENTS.md` (checkout luar, tidak di-commit)
- Lock SHA upstream dan overlay: `android/upstream.lock` dan `android/core/`
- Rencana sumber lengkap: `C:\Users\Yuu\.opencode\plan\android-port.md` (dokumen perencanaan lokal)
