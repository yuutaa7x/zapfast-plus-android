# Product Requirements Document: ZapFast Plus Android Native

## 1. Informasi Dokumen

| Item | Nilai |
|---|---|
| Produk | ZapFast Plus Android Native |
| Platform | Android native, Kotlin + Jetpack Compose |
| Core | Rust `zapfast-plus` lewat UniFFI/JNI |
| Status | Draft rencana, belum implementasi |
| Sumber kebutuhan | `C:\Users\Yuu\.opencode\plan\android-port.md` |
| Repo | `https://github.com/yuutaa7x/zapfast-plus-android.git` |
| Branch kerja | `dev`; `main` untuk build stabil |
| Pengguna | Pemilik repo sendiri, pemakaian pribadi |
| Distribusi | APK sideload pribadi, bukan Play Store/F-Droid |

## 2. Ringkasan Produk

ZapFast Plus Android Native adalah client WhatsApp pribadi untuk Android yang memakai core Rust `zapfast-plus` sebagai sumber kebenaran protokol, worker, archive, setting, backup, dan state machine panggilan. UI ditulis native dengan Kotlin dan Jetpack Compose. Aplikasi tetap mengikuti update kode `zapfast-plus` dari repo ini, tetapi tidak membawa shell desktop, tray, updater desktop, atau mesin `ffmpeg` eksternal.

Fitur utama yang diminta:

- multi-akun dengan data, cache, dan kunci terpisah per akun;
- chat pribadi, grup, channel;
- media dan voice note;
- status, termasuk anti-delete status;
- notifikasi dengan balas cepat dan foreground service;
- backup dan restore `.zfbackup`;
- panggilan suara dan video 1:1 maupun grup;
- lima fitur GB: anti-delete status, anti-delete pesan, preview view-once, view-once bisa dibuka berkali-kali, upload status HD tanpa kompresi;
- opsi panggilan: HD Video Call, noise suppression cerdas yang bisa dimatikan, dan Data Saver untuk panggilan suara/video.

## 3. Tujuan dan Target Pengguna

### 3.1 Tujuan

1. Menyediakan aplikasi Android native yang bisa dipakai harian untuk akun pribadi WhatsApp.
2. Memakai ulang semaksimal mungkin core Rust `zapfast-plus`, termasuk fitur GB dan engine panggilan `whatsapp-rust`, tanpa menulis ulang protokol.
3. Menjaga perubahan file bersama tetap kecil agar update upstream `zapfast-plus` mudah di-merge atau di-rebase.
4. Memberi pengalaman UI yang konsisten dengan WhatsApp dan ZapFast desktop asli.
5. Menyediakan APK arm64 yang bisa di-build otomatis dari `main` lewat GitHub Actions pribadi.

### 3.2 Target Pengguna

- Pemilik repo sendiri, satu pengguna, dipakai di perangkat Android pribadi.
- Tidak ada target komersial, tidak ada multi-tenant, tidak ada dukungan pelanggan.
- Boleh memakai beberapa akun WhatsApp dalam satu aplikasi.

## 4. Scope

### 4.1 In-Scope

- Aplikasi Kotlin + Jetpack Compose di `android/app`.
- Crate Rust cdylib UniFFI/JNI di `android/rust`.
- Lapisan mobile Rust di `src/mobile/` untuk state, DTO, dan adaptasi core.
- Build Android tanpa dependensi desktop lewat fitur `desktop` dan `android` di `Cargo.toml`.
- Multi-akun, chat pribadi/grup/channel, media, voice note, status.
- Lima fitur GB yang disebut di ringkasan.
- Panggilan suara dan video 1:1 dan grup, termasuk call link.
- Opsi HD Video Call, noise suppression cerdas, Data Saver panggilan.
- Backup dan restore `.zfbackup` lewat Storage Access Framework.
- Foreground service, notifikasi Android, autostart setelah reboot, reconnect.
- Keystore Android untuk kunci SQLCipher per akun.
- Android Keystore, MediaStore, Photo Picker/SAF, FileProvider.
- Media3 ExoPlayer dan Media3 Transformer/MediaCodec untuk video.
- Workflow GitHub Actions pembangun APK pribadi arm64.
- Lokalisasi minimal Bahasa Indonesia dan Inggris.

### 4.2 Non-Goals

Fitur berikut secara tegas tidak dibuat dalam scope ini:

- rilis atau keperluan Play Store/F-Droid;
- translator inline;
- browser internal;
- auto-reply dan scheduled messages;
- sticker maker;
- custom theme catalog;
- app lock;
- tray, dock, autostart desktop, custom titlebar, single-instance desktop;
- updater desktop `fastframe-update`;
- binary `ffmpeg` eksternal di Android;
- fallback plaintext untuk Keystore atau SQLCipher;
- fallback diam-diam saat upload status HD membutuhkan encode ulang;
- fitur di luar yang tercantum di plan sumber.

## 5. Functional Requirements

Setiap requirement memakai format `FR-XX`. Kriteria ukur ada di Section 9.

### 5.1 Akun dan Isolasi Data

- **FR-01 Pairing akun**: Pengguna dapat memilih Tambah Akun, menampilkan QR pairing dari core, lalu menautkan perangkat. Status pairing dan error harus tampil jelas.
- **FR-02 Isolasi penyimpanan**: Setiap akun memakai folder `state/accounts/<id>/` dan `cache/accounts/<id>/`; `session.db`, `archive.db`, cache media, sticker, status, dan metadata lain tidak boleh tercampur antar akun.
- **FR-03 Isolasi kunci**: Setiap akun memiliki kunci SQLCipher acak sendiri yang dibungkus AES-GCM dengan kunci non-exportable Android Keystore. Alias kunci berbeda per akun. Tidak ada fallback plaintext.
- **FR-04 Multi-backend**: Satu foreground service dapat menjalankan beberapa `Backend` akun. Penghapusan akun menghentikan backend, menghapus folder akun, lalu menghapus alias Keystore akun tersebut.
- **FR-05 Receipt hanya untuk yang dibaca**: Read receipt, delivered receipt, dan receipt chat lain hanya dikirim untuk akun dan chat yang sedang aktif dibuka atau memenuhi perilaku core desktop. Event dari akun yang tidak aktif hanya memperbarui state dan notifikasi akun itu.
- **FR-06 Switcher akun**: UI menampilkan daftar akun berisi avatar, nama/nomor, jumlah unread per akun, akun aktif, tombol tambah akun, dan hapus akun.
- **FR-07 Notifikasi per akun**: Setiap notifikasi membawa `AccountId`; klik notifikasi membuka akun yang benar lalu chat yang benar. Tawaran panggilan dari akun lain mengikuti aturan satu panggilan aktif lintas akun.

### 5.2 Chat, Grup, Channel, Media, Voice Note

- **FR-08 Daftar chat dan pencarian**: Menampilkan chat pribadi, grup, channel, unread, arsip/pin/favorite sesuai data core, dengan pencarian chat/kontak.
- **FR-09 Percakapan**: Membuka percakapan menampilkan pesan teks, media, dokumen, voice note, sticker, GIF, poll, call log, status pesan, dan indikator unread.
- **FR-10 Aksi pesan**: Mendukung balas, kutipan, reaksi, edit, hapus, selectable text, copy, forward, dan aksi lain yang already tersedia di core/UI desktop sesuai cakupan plan.
- **FR-11 Kirim pesan dasar**: Mengirim teks, lampiran media, dokumen, voice note, dan balasan. Semua pengiriman lewat `Command` core yang sudah ada.
- **FR-12 Media**: Foto dan video dapat dikirim dan dilihat; gambar memakai Coil/`image`, video dan voice memakai Media3 ExoPlayer; animasi/Lottie sesuai dukungan Android; encode voice memakai modul `voice` Rust.
- **FR-13 Voice note**: Merekam lewat AudioRecord/AAudio, memproses lewat modul `voice` Rust, memutar lewat Media3 ExoPlayer atau fallback codec Rust yang tersedia, dan menampilkan waveform.
- **FR-14 Sticker, emoji, GIF**: Picker dan pemutaran mengikuti data core; tidak ada editor sticker maker.
- **FR-15 Grup dan channel**: Melihat dan mengirim pesan, melihat info grup, admin grup, poll, daftar kontak, dialog status, dan indikator unread yang tersedia di core. Channel tidak diedit sebagai grup biasa.
- **FR-16 Status viewer dan publisher**: Melihat status, mengirim status foto/video, menghapus status, melihat daftar kontak/status, dan memutar media status.

### 5.3 Lima Fitur GB

- **FR-17 Anti-delete pesan**: Saat `gb.anti_delete_messages` aktif, pesan yang di-revoke pengirim tetap disimpan lokal dan ditandai di UI sebagai pesan yang dipertahankan. Perilaku worker existing di `src/backend/worker.rs` dipakai ulang.
- **FR-18 Anti-delete status**: Saat `gb.anti_delete_status` aktif, status yang dihapus pengirim tetap tersimpan dan bisa dilihat dari penyimpanan lokal.
- **FR-19 Preview view-once**: `preserve_view_once` aktif. Media view-once yang masuk diunduh dan disimpan terenkripsi lokal, lalu UI menampilkan kartu blur/preview dengan tombol buka (`view_once_reveal_on_click`).
- **FR-20 View-once dibuka berkali-kali**: Setelah unduhan pertama berhasil, media view-once tersimpan lokal dan bisa dibuka ulang tanpa meminta kunci baru ke pengirim. Pairing Android memakai profil mobile `ClientProfile::android` / `ANDROID_PHONE` secara default. Tidak mengirim ulang played receipt untuk pembukaan ulang.
- **FR-21 Upload status HD tanpa kompresi**: Hanya ada satu opsi kualitas status, yaitu HD. Tidak ada mode Tinggi atau Asli terpisah.
  - Foto dikirim apa adanya tanpa resize dan tanpa re-encode jika JPEG valid dan ukuran di bawah batas WhatsApp. Thumbnail dibuat terpisah.
  - Video dikirim apa adanya jika MP4 H.264/AAC dan durasi serta ukuran memenuhi batas status.
  - Jika file tidak kompatibel atau melebihi batas, aplikasi wajib memberi tahu bahwa WhatsApp tidak akan menerima file mentah, lalu menawarkan encode ulang ke kualitas HD tertinggi dengan persetujuan eksplisit pengguna. Tidak boleh ada fallback diam-diam.
  - Encode ulang video di Android hanya memakai Media3 Transformer/MediaCodec. Tidak boleh memanggil binary `ffmpeg`.

### 5.4 Backup dan Restore

- **FR-22 Backup `.zfbackup`**: Pengguna dapat membuat backup lewat SAF `CreateDocument`. Backup memakai format dan logika `src/archive/backup.rs` serta worker `src/backend/worker/backup.rs`. Pengguna dapat memilih akun atau semua akun, memberi password bila format mendukung, melihat progress, dan mendapat konfirmasi.
- **FR-23 Restore `.zfbackup`**: Pengguna dapat memilih file lewat SAF `OpenDocument`, memasukkan password, memilih akun atau semua akun, melihat progress, dan mengonfirmasi.
- **FR-24 Restore aman**: Sebelum restore, worker akun terkait dihentikan. File divalidasi dan di-decrypt ke staging. Jika password salah, file rusak, atau validasi gagal, data live tidak boleh ditimpa. Jika validasi berhasil, data diganti atomik lalu service dimulai ulang.
- **FR-25 Tanpa sisa sementara**: File backup sementara tidak ditinggalkan di cache setelah backup atau restore selesai, baik sukses maupun gagal.

### 5.5 Panggilan Suara dan Video

- **FR-26 Panggilan suara dan video**: Mendukung panggilan suara/video 1:1, panggilan grup, dan call link memakai `src/calls.rs`, `src/call_audio/`, `src/video_rate.rs`, dan engine `whatsapp-rust`.
- **FR-27 Audio panggilan**: Audio memakai Oboe/AAudio atau `AudioRecord`/`AudioTrack` 16 kHz mono dengan `MODE_IN_COMMUNICATION`, routing earpiece/speaker/Bluetooth. AEC3 Rust di `call_audio/echo.rs` tetap dipakai; AEC bawaan Android dimatikan agar tidak ganda.
- **FR-28 Nada panggil dan ringtone**: Ringtone dan nada panggil memakai AudioTrack/ToneGenerator Android.
- **FR-29 Panggilan masuk**: Notifikasi `CallStyle` dengan aksi jawab/tolak, activity panggilan layar penuh, `fullScreenIntent`, dan foreground service tipe `microphone` dan `camera` selama panggilan.
- **FR-30 Satu panggilan aktif lintas akun**: Hanya satu panggilan aktif. Tawaran dari akun lain ditolak seperti perilaku desktop.
- **FR-31 Noise suppression cerdas**: Default aktif dengan saklar off di pengaturan dan saat panggilan. Mode cerdas menilai noise floor dan aktivitas suara dari mikrofon, lalu menaikkan atau menurunkan kekuatan suppression sonora secara adaptif. AEC3 tetap berjalan. Saat dimatikan, tahap noise suppression dilewati dan audio mikrofon dikirim setelah AEC saja. `call_audio/chain.rs` diperluas agar kekuatan suppression bisa diatur runtime.
- **FR-32 HD Video Call**: Ada saklar HD Video Call di pengaturan panggilan.
  - Saat panggilan video dimulai, aplikasi memindai kamera depan dan belakang lewat Camera2/CameraX untuk resolusi yang didukung dan ada/tidaknya rentang frame rate 60 fps.
  - Jika 60 fps didukung: target 60 fps dengan resolusi tertinggi yang didukung, urutan 1080p lalu 720p.
  - Jika 60 fps tidak didukung: target 30 fps dengan resolusi tertinggi yang didukung, urutan 1080p lalu 720p.
  - Pacing frame menargetkan 30 atau 60 fps penuh sesuai mode, bukan 25 fps campuran seperti `video_rate.rs` desktop.
  - Encoder memakai MediaCodec hardware bila tersedia, fallback openh264 Rust.
  - 30 fps penuh di 1080p/720p adalah target awal, bukan jaminan. Saat jaringan, encoder, suhu, atau kamera menuntut, aplikasi boleh menurunkan resolusi (misalnya 1080p ke 720p) atau menurunkan fps, mana yang paling menjaga panggilan tetap jalan.
  - Tidak ada batas keras fps minimum. Penurunan karena kamera sendiri diterima dan dicatat di log panggilan; penurunan karena adaptive logic juga dicatat.
- **FR-33 Data Saver for Call / Video Call**: Ada saklar Data Saver di pengaturan panggilan.
  - Panggilan suara: bitrate codec turun ke 64 kbps dari normal 96/128 kbps.
  - Panggilan video: bitrate video dan resolusi diturunkan 50%, misalnya 1080p menjadi 540p dan 720p menjadi 360p.
  - Fps menargetkan 30 atau 60 sesuai mode HD dan tetap bisa adaptif turun bila kondisi menuntut.
  - Jika `whatsapp-rust` belum membuka pengaturan bitrate/fps codec, bridge menambahkan API tipis dan patch diajukan ke upstream atau dipin perubahan yang disetujui. Status pastinya `[PERLU VERIFIKASI REPO]`.

### 5.6 Shell Android

- **FR-34 Foreground service**: Satu foreground service menjalankan runtime tokio dan semua backend akun dengan tipe `specialUse`. Notifikasi persisten menampilkan jumlah akun/chat unread.
- **FR-35 Reconnect dan doze**: Service reconnect saat jaringan berubah dan setelah doze. Aplikasi menyediakan opsi meminta pengecualian optimasi baterai.
- **FR-36 Notifikasi pesan**: Notifikasi pesan memakai `MessagingStyle` dengan tag per akun, balas cepat, dan buka chat di akun yang benar. Channel dipisah untuk pesan, status, dan panggilan.
- **FR-37 Storage Android**: Photo Picker/SAF untuk mengirim file, MediaStore untuk menyimpan ke galeri/Download, FileProvider untuk share.
- **FR-38 Izin runtime**: Meminta izin notifikasi, mikrofon, kamera, dan Bluetooth saat dibutuhkan.
- **FR-39 Autostart reboot**: Setelah reboot, service dan backend akun yang relevan dibuka ulang.

### 5.7 UI dan UX

- **FR-40 Konsistensi visual**: Arah visual dan perilaku mengikuti WhatsApp dan ZapFast desktop asli, bukan desain baru. Anatomi chat, composer, bubble, media viewer, status, panggilan, dialog, dan pengaturan dipertahankan. Warna, tipografi, radius, ikon, dan spacing meniru tema ZapFast.
- **FR-41 Komponen Compose**: Memakai Material 3 secukupnya untuk input, gesture, dan aksesibilitas Android, dengan tampilan diwarnai palet ZapFast. Tidak ada layout eksperimental atau fitur UI yang tidak ada di WhatsApp/ZapFast.
- **FR-42 Layar wajib**: onboarding/QR pair, pilih akun, daftar chat, pencarian, percakapan, composer dengan lampiran, voice note, emoji/sticker/GIF, penampil media, status viewer dan publisher, daftar panggilan, layar panggilan, backup/restore, pengaturan.
- **FR-43 Navigasi mobile**: Rail vertikal desktop dipetakan ke bottom bar atau tab atas seperti ZapFast Plus. Chat list dan percakapan mengikuti pola WhatsApp. Panel info menjadi layar penuh atau bottom sheet.
- **FR-44 Komponen dipertahankan**: Dialog info grup, admin grup, poll, daftar kontak, dialog status, indikator unread, banner panggilan.
- **FR-45 Bahasa**: Mengikuti locale Android, minimal Bahasa Indonesia dan Inggris.

### 5.8 Build, Update, dan Operasional

- **FR-46 Mobile bridge**: Crate `android/rust` membungkus core lewat UniFFI/JNI dan menghasilkan `libzapfast_android.so`. Aplikasi Kotlin/Compose memanggil bridge.
- **FR-47 Build terpisah dari desktop**: Dependensi desktop di root `Cargo.toml` opsional di balik fitur `desktop` dengan default tetap aktif untuk desktop. Build Android memakai `--no-default-features --features android`. Modul desktop (`ui`, `app`, `account`, tray, update, titlebar) tidak dikompilasi di Android.
- **FR-48 APK dari repo**: Update kode dari `zapfast-plus` langsung terpakai saat build Android berikutnya. Workflow GitHub Actions membangun APK arm64 setiap push ke `main` atau manual, menandatangani dengan keystore rahasia repo, dan mengunggah APK sebagai artifact/release pribadi.
- **FR-49 Tanpa updater desktop**: Android tidak memakai `fastframe-update`. Update APK diunduh dari release pribadi atau build lokal.

## 6. Non-Functional Requirements

### 6.1 Keamanan dan Privasi

- **NFR-01** Arkib lokal memakai SQLCipher. Kunci acak per akun dibungkus AES-GCM dengan kunci non-exportable di Android Keystore.
- **NFR-02** Tidak ada fallback plaintext bila Keystore gagal, terkunci, atau alias tidak ada. Aplikasi harus gagal aman, bukan membuka archive dengan kunci sementara.
- **NFR-03** Media view-once yang dipertahankan disimpan terenkripsi dengan kunci per akun, konsisten dengan perilaku `preserve_view_once`.
- **NFR-04** Tidak boleh log isi pesan, nomor telepon, kunci, QR payload, atau path privat di level yang ikut terkirim bersama laporan bug. Redaksi mengikuti `fastframe_log::redact` atau redaksi setara.
- **NFR-05** Tidak ada telemetri, hosted backend, atau pengiriman data ke pihak ketiga.
- **NFR-06** Izin Android diminta seminimal mungkin: notifikasi, mikrofon, kamera, Bluetooth hanya saat fitur terkait dipakai.

### 6.2 Reliabilitas dan Integritas Data

- **NFR-07** Restore `.zfbackup` wajib melewati staging dan validasi sebelum mengganti file live. Gagal validasi berarti data live tidak berubah.
- **NFR-08** Penghapusan akun tidak boleh menghapus data akun lain.
- **NFR-09** Koneksi harus pulih setelah reboot, doze, dan perubahan jaringan tanpa membuka aplikasi ulang.
- **NFR-10** Worker akun tersembunyi tidak boleh mengirim receipt baca atau mengubah dialog/UI akun aktif.

### 6.3 Performa dan Hardware

- **NFR-11** Encoder video panggilan memprioritaskan MediaCodec hardware; fallback openh264 Rust jika hardware tidak tersedia.
- **NFR-12** Audio panggilan berjalan near-realtime 16 kHz mono dengan buffer yang cukup untuk AEC3 dan routing Android.
- **NFR-13** Payload media besar tidak boleh melewati FFI sebagai JSON atau byte array raksasa; gunakan path file atau streaming.
- **NFR-14** UI Compose harus responsif saat loading chat, media, dan sinkronisasi; decode/encode berat dilakukan di luar main thread.

### 6.4 Kompatibilitas dan Build

- **NFR-15** Target ABI: `aarch64-linux-android` untuk perangkat dan `x86_64-linux-android` untuk emulator.
- **NFR-16** Desktop tetap dapat di-build dan lolos seluruh pemeriksaan Rust setelah perubahan gating.
- **NFR-17** Perubahan file bersama dibatasi pada `Cargo.toml`, `src/lib.rs`, beberapa `cfg`, dan abstraksi layanan platform. Kode baru sebisa mungkin di `src/mobile/`, `android/rust/`, dan `android/`.
- **NFR-18** Format dan perilaku `.zfbackup` harus kompatibel dengan logic `src/archive/backup.rs` yang already ada.
- **NFR-19** Lokalisasi minimal Indonesia dan Inggris untuk seluruh string baru.

### 6.5 Pemeliharaan dan Sinkronisasi Upstream

- **NFR-20** Update upstream `zapfast-plus` harus bisa di-merge atau di-rebase tanpa konflik besar. Perubahan Android diusahakan berada di file terpisah.
- **NFR-21** Repo memakai remote `origin` pribadi dan `upstream` ke `zapfast-plus`. Branch `main` stabil dan `dev` untuk pengembangan aktif.
- **NFR-22** Setiap perubahan di-commit terpisah dengan Conventional Commits. Push ke remote hanya setelah persetujuan pengguna.

## 7. Risks, Constraints, dan Assumptions

| Kode | Risiko/Constraint | Dampak | Mitigasi |
|---|---|---|---|
| R-01 | WhatsApp bisa memblokir akun yang memakai client tidak resmi | Akun pribadi berisiko suspend | Terima risiko pribadi, tidak pakai automation, dokumentasikan peringatan |
| R-02 | Anti-delete dan buka ulang view-once melewati kontrol privasi pengirim | Risiko etika dan perubahan perilaku server | Hanya untuk pemakaian pribadi, dokumentasikan, jangan kirim ulang receipt |
| R-03 | Anti-delete hanya lokal | Pesan yang dihapus sebelum tersimpan tidak bisa diselamatkan | Dokumentasikan batas, uji pada perangkat |
| R-04 | Status tanpa kompresi hanya mungkin untuk file kompatibel dan dalam batas WhatsApp | Format lain harus encode ulang | Wajib persetujuan pengguna, tanpa fallback diam-diam |
| R-05 | Deteksi 60 fps API kamera belum tentu stabil saat low light | Fps aktual bisa lebih rendah | Ukur frame aktual, catat log, target adaptif tanpa hard floor |
| R-06 | Bitrate panggilan 64 kbps dan batas fps bergantung API `whatsapp-rust` | Butuh patch upstream atau pin perubahan | `[PERLU VERIFIKASI REPO]`, siapkan API tipis dan patch |
| R-07 | Encode 1080p60 butuh MediaCodec hardware | Perangkat tanpa hardware encoder bisa turun kualitas | Fallback 720p, uji perangkat nyata |
| R-08 | Cross-compile SQLCipher + OpenSSL, ring, opus, openh264, sonora ke Android | Blocker build awal | Spike Fase 1, pilih toolchain NDK yang terbukti |
| R-09 | Context menu dan shortcut desktop banyak | Fitur desktop bisa hilang saat port | Petakan secara eksplisit ke Compose, utamakan anatomi WhatsApp/ZapFast |
| R-10 | Update upstream menyentuh `Cargo.toml`, `lib.rs`, worker | Konflik merge | Batasi perubahan file bersama, dokumentasikan insiden konflik |
| R-11 | `ffmpeg` tidak tersedia di Android | Video status HD dan split video harus diubah | Media3 Transformer/MediaCodec hanya saat disetujui |
| R-12 | Keystore terkunci saat boot | Archive tidak bisa dibuka | Gagal aman, minta unlock perangkat, tidak fallback plaintext |

### Assumptions

- Aplikasi dipakai oleh satu pemilik dengan perangkat Android yang mendukung Android Keystore, SAF, Media3, CameraX, dan foreground service.
- APK yang diuji adalah build arm64 dengan NDK dan target Rust yang dikunci.
- `whatsapp-rust` pada commit yang dipin di `Cargo.toml` continue dipakai sampai patch bitrate/fps disetujui upstream.
- Detail API `whatsapp-rust` yang belum terbaca di repo lokal ditandai `[PERLU VERIFIKASI REPO]` dan wajib diverifikasi sebelum patch.
- Versi minimum Android belum ditetapkan di sumber; ditentukan saat spike Fase 1 berdasarkan dukungan NDK, CameraX, Media3, dan Keystore. `[PERLU VERIFIKASI REPO]`

## 8. Asumsi Desain Teknis Tinggi

- `zapfast` Rust tetap sumber kebenaran untuk protokol `whatsapp-rust`, `Command`, `Event`, worker, archive, `gb.rs`, backup, dan `calls.rs`.
- `android/rust` adalah cdylib UniFFI/JNI baru. DTO UniFFI stabil, tanpa `egui::*` dan tanpa `fastframe_shell::Waker`.
- `android/app` adalah aplikasi Kotlin/Compose yang memanggil bridge.
- `Cargo.toml` memiliki fitur `desktop` default dan fitur `android`; build Android memakai `--no-default-features --features android`.
- Satu foreground service Android menjalankan runtime tokio untuk semua akun. Event akun tidak aktif diproses untuk state/notifikasi akun itu saja.
- Android memakai Keystore, AAudio/Oboe, CameraX/Camera2, Media3, MediaStore/SAF, dan `CallStyle` notification.
- Desktop tetap menjadi default dan tidak boleh rusak.

## 9. Acceptance Criteria

Setiap area memiliki kriteria terukur. Semua item harus lolos di perangkat nyata sebelum dianggap selesai.

### 9.1 Akun dan Multi-Akun

- [ ] Menghubungkan akun lewat QR berhasil dan status pairing tampil jelas.
- [ ] Menambah akun kedua membuat `state/accounts/<id2>/` dan `cache/accounts/<id2>/` tanpa menyentuh file akun pertama.
- [ ] Alias Keystore akun pertama dan kedua berbeda; menghapus akun kedua tidak membuat akun pertama gagal dibuka.
- [ ] Event dari akun B tidak mengubah chat aktif akun A dan tidak mengirim receipt baca akun A.
- [ ] Notifikasi akun B membuka akun B dan chat yang benar saat diklik.
- [ ] Menghapus akun menghentikan backend, menghapus foldernya, dan menghapus alias Keystore-nya.

### 9.2 Chat, Media, Voice Note, Status

- [ ] Kirim dan terima teks, foto, video, dokumen, voice note, sticker, dan GIF di chat pribadi dan grup.
- [ ] Membuka chat menandai dibaca hanya untuk chat aktif akun aktif.
- [ ] Balas cepat dari notifikasi mengirim pesan ke chat dan akun yang benar.
- [ ] Voice note direkam, dikirim, dan diputar dengan waveform yang benar.
- [ ] Status pengguna dan kontak tampil, bisa diputar, dan status baru bisa dipublikasikan.

### 9.3 Lima Fitur GB

- [ ] Anti-delete pesan: pesan yang dihapus pengirim tetap tampil lokal dengan penanda.
- [ ] Anti-delete status: status yang dihapus pengirim tetap tampil dari cache lokal.
- [ ] Preview view-once: kartu blur tampil dan tombol buka membuka media.
- [ ] View-once berkali-kali: media yang sama dapat dibuka minimal dua kali tanpa meminta kunci baru; log memastikan tidak ada pengiriman ulang played receipt.
- [ ] Status HD foto: upload file asli JPEG di bawah batas tidak mengubah ukuran byte atau dimensi. Perangkat tujuan mengunduh file dengan dimensi dan ukuran sesuai file sumber.
- [ ] Status HD video: MP4 H.264/AAC yang memenuhi syarat diunggah apa adanya; perangkat tujuan melihat resolusi dan durasi sesuai sumber.
- [ ] File PNG/HEIC/WebM atau di atas batas: aplikasi menampilkan peringatan dan meminta persetujuan sebelum encode ulang. Tidak ada re-encode diam-diam.
- [ ] Tidak ada pemanggilan binary `ffmpeg` di build Android; log dan dependency inspection membuktikannya.

### 9.4 Backup dan Restore

- [ ] Backup akun tunggal menghasilkan `.zfbackup` yang bisa di-restore ke akun yang sama.
- [ ] Backup semua akun menghasilkan bundle yang bisa di-restore dan mempertahankan isolasi tiap akun.
- [ ] Restore dengan password salah ditolak tanpa mengubah data live.
- [ ] Restore file rusak/terpotong ditolak tanpa mengubah data live.
- [ ] Restore valid mengganti data secara atomik, me-restart service, dan chat tampil kembali.
- [ ] Setelah backup/restore tidak ada file temporary di cache.

### 9.5 Panggilan Suara dan Video

- [ ] Panggilan suara 1:1 tersambung dua arah dengan audio jernih.
- [ ] Panggilan video 1:1 tersambung dua arah dengan video dan audio.
- [ ] Panggilan grup suara dan video berjalan dengan tile per peserta.
- [ ] Call link bisa dibuka dan masuk ke panggilan.
- [ ] HD Video Call mendeteksi dukungan 60 fps kamera depan dan belakang. Log mencatat resolusi dan fps target aktual.
- [ ] Saat 60 fps didukung, target 60 fps; saat tidak, target 30 fps. Bila adaptive menurunkan resolusi atau fps, perubahan tercatat di log.
- [ ] Noise suppression cerdas aktif default, bisa dimatikan saat panggilan, dan perubahan perilaku audio terukur.
- [ ] Data Saver panggilan suara memakai 64 kbps dan Data Saver video menurunkan bitrate serta resolusi 50%. Fps tetap target 30/60 atau adaptif turun dengan log.

### 9.6 Shell Android

- [ ] Foreground service tetap hidup dengan notifikasi persisten saat aplikasi di background.
- [ ] Notifikasi `MessagingStyle` menampilkan aksi balas cepat yang berfungsi.
- [ ] Panggilan masuk menampilkan notifikasi `CallStyle` dengan aksi jawab/tolak dan layar penuh saat perangkat tidak terkunci.
- [ ] Permissions notifikasi, mikrofon, kamera, dan Bluetooth diminta saat dibutuhkan dan ditolak dengan aman.
- [ ] Reconnect berhasil setelah mode pesawat, pindah Wi-Fi/seluler, dan doze.
- [ ] Autostart setelah reboot membuka kembali service dan backend.

### 9.7 Build dan Verifikasi

- [ ] `cargo fmt --all --check` lolos.
- [ ] `cargo clippy --locked --all-targets -- -D warnings` lolos.
- [ ] `cargo clippy --locked --all-targets --all-features -- -D warnings` lolos.
- [ ] `cargo test --locked --all-targets` lolos.
- [ ] `cargo test --locked --all-targets --all-features` lolos.
- [ ] `RUSTDOCFLAGS='-D warnings' cargo doc --locked --all-features --no-deps` lolos.
- [ ] Build Rust Android `aarch64-linux-android` dan `x86_64-linux-android` lolos lewat `cargo ndk`.
- [ ] `./gradlew assembleDebug` lolos.
- [ ] APK arm64 dari workflow GitHub Actions di branch `main` terunggah sebagai artifact/release pribadi dan bisa dipasang.
- [ ] UI mengikuti anatomi WhatsApp/ZapFast; pemeriksaan visual memakai data sintetis atau demo, screenshot tidak di-commit ke repo.

## 10. Traceability ke Plan Sumber

- Tujuan dan scope: `android-port.md` bagian Tujuan, Temuan kode, Arsitektur.
- Fitur GB: Workstream 7.
- Panggilan dan opsi: Workstream 8.
- Multi-akun dan backup: Workstream 4 dan 5.
- UI: Workstream 6.
- Build/update: Workstream 9.
- Verifikasi: Workstream 10.
- Urutan kerja dan risiko: bagian Urutan kerja dan Risiko dan batasan.
