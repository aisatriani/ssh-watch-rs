# SSH Watch RS

**Real-time SSH Login Monitoring Bot built with Rust and Tokio.**

SSH Watch RS adalah aplikasi monitoring keamanan server Linux yang membaca aktivitas autentikasi SSH dari `systemd journal` dan mengirimkan notifikasi secara real-time ke Telegram.

Aplikasi ini dibuat menggunakan Rust dengan pendekatan asynchronous menggunakan Tokio, sehingga dapat berjalan sebagai background service dengan penggunaan resource yang ringan.

## Features

- **Real-time SSH monitoring** — Memantau aktivitas autentikasi SSH menggunakan `journalctl`.
- **Telegram notifications** — Mengirim notifikasi ketika terjadi login SSH berhasil maupun gagal.
- **Login information** — Menampilkan username, source IP, authentication method, status, dan timestamp.
- **JSON journal parsing** — Membaca dan memproses output JSON dari systemd journal.
- **Async runtime** — Menggunakan Tokio untuk menangani proses asynchronous dan komunikasi antar-task.
- **Systemd integration** — Berjalan sebagai systemd service dan otomatis aktif saat server boot.
- **Automatic restart** — Systemd dapat menjalankan ulang aplikasi ketika proses mengalami kegagalan.
- **GitHub Releases** — Binary Linux dapat dibangun dan dipublikasikan secara otomatis menggunakan GitHub Actions.


## Installation

### Automatic Installation

SSH Watch RS menyediakan installer untuk mengunduh binary terbaru dari GitHub Releases dan mengonfigurasi systemd service secara otomatis.

Jalankan:

```bash
curl -fsSL https://raw.githubusercontent.com/aisatriani/ssh-watch-rs/main/install.sh -o install.sh

sudo bash install.sh
```

Installer akan:

1. Mengunduh binary release terbaru.
2. Mengunduh checksum SHA256.
3. Memverifikasi integritas file.
4. Membuat system user `ssh-watch`.
5. Mengatur akses baca systemd journal.
6. Memasang binary ke `/opt/ssh-watch-rs`.
7. Membuat systemd service.
8. Mengaktifkan service.

Jika konfigurasi belum tersedia, installer akan membuat file konfigurasi awal.

### Configuration

Edit konfigurasi:

```bash
sudo nano /opt/ssh-watch-rs/config.toml
```

Contoh konfigurasi:

```toml
[telegram]
bot_token = "YOUR_TELEGRAM_BOT_TOKEN"
chat_id = "YOUR_TELEGRAM_CHAT_ID"

[ssh]
journal_unit = "ssh"
summary_interval_minutes = 60
```

Keterangan:

| Parameter | Deskripsi |
|---|---|
| `bot_token` | Token Telegram Bot |
| `chat_id` | Telegram chat tujuan notifikasi |
| `journal_unit` | Nama systemd SSH service, misalnya `ssh` atau `sshd` |
| `summary_interval_minutes` | Interval summary login dalam menit |

Pastikan `journal_unit` sesuai dengan nama service SSH pada distribusi Linux yang digunakan.

**Security:** Jangan membagikan `config.toml` atau mengunggahnya ke repository publik karena berisi Telegram Bot Token.

### Start Service

Setelah konfigurasi selesai:

```bash
sudo systemctl start ssh-watch-rs
```

Periksa status:

```bash
sudo systemctl status ssh-watch-rs
```

## Systemd Management

Beberapa perintah yang berguna:

| Command | Description |
|---|---|
| `systemctl start ssh-watch-rs` | Start service |
| `systemctl stop ssh-watch-rs` | Stop service |
| `systemctl restart ssh-watch-rs` | Restart service |
| `systemctl status ssh-watch-rs` | Check service status |
| `systemctl enable ssh-watch-rs` | Enable autostart |
| `systemctl disable ssh-watch-rs` | Disable autostart |

### Monitoring Logs

Melihat log aplikasi secara real-time:

```bash
sudo journalctl -u ssh-watch-rs -f
```

Melihat 100 log terakhir:

```bash
sudo journalctl -u ssh-watch-rs -n 100
```

## Telegram Notification

Contoh format notifikasi:

```text
🟢 SSH LOGIN SUCCESS

SSH Login Berhasil
━━━━━━━━━━━━━━━
👤 Username: root
🌐 Source IP: 192.168.1.100
🔑 Auth Method: Public Key
🕒 Timestamp: 2026-12-22 02:24:00 UTC

SSH Watch • Server Security Monitor
```

Untuk login gagal, status notifikasi akan ditampilkan sebagai `SSH LOGIN FAILED`.

## Updating

Untuk memperbarui aplikasi ke release terbaru, jalankan kembali installer:

```bash
sudo bash install.sh
```

Installer akan mengunduh binary terbaru dan mengganti binary yang lama tanpa menghapus konfigurasi yang sudah ada.

## Uninstallation

Jika tersedia `uninstall.sh`:

```bash
sudo bash uninstall.sh
```

Script uninstall akan menghapus systemd service dan menonaktifkannya. Binary, konfigurasi, dan system user dipertahankan agar tidak terhapus secara tidak sengaja.

## Build From Source

### Requirements

- Rust stable
- Cargo
- Git
- pkg-config
- GCC / build-essential

Clone repository:

```bash
git clone https://github.com/USERNAME/ssh-watch-rs.git

cd ssh-watch-rs
```

Build:

```bash
cargo build --release
```

Binary akan tersedia di:

```text
target/release/ssh-watch-rs
```

Menjalankan test:

```bash
cargo test
```

## GitHub Actions & Releases

Project ini menggunakan GitHub Actions untuk membangun binary Linux secara otomatis.

Setiap kali Git tag dengan format `v*` di-push, workflow akan:

1. Menyiapkan build environment Debian 11.
2. Menginstal Rust stable.
3. Menjalankan release build.
4. Membuat archive binary.
5. Menghasilkan SHA256 checksum.
6. Mempublikasikan artifact ke GitHub Releases.

Membuat release baru:

```bash
git tag v0.1.0
git push origin v0.1.0
```

Contoh nama release artifact:

```text
ssh-watch-rs-linux-x86_64.tar.gz
ssh-watch-rs-linux-x86_64.tar.gz.sha256
```

Binary dibangun menggunakan Debian 11 sebagai baseline kompatibilitas GLIBC untuk Linux x86_64.

## Project Structure

```text
ssh-watch-rs/
├── .github/
│   └── workflows/
│       └── release.yml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── app.rs
│   ├── config.rs
│   ├── event.rs
│   ├── journal.rs
│   ├── parser.rs
│   ├── stats.rs
│   ├── notifier.rs
│   ├── scheduler.rs
│   └── telegram/
│       ├── mod.rs
│       └── client.rs
├── tests/
├── Cargo.toml
├── Cargo.lock
├── config.example.toml
├── install.sh
├── uninstall.sh
└── README.md
```

## Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Main programming language |
| Tokio | Asynchronous runtime |
| systemd journal | SSH log source |
| Serde / Serde JSON | JSON serialization and parsing |
| Chrono | Date and time handling |
| Reqwest | Telegram HTTP API client |
| TOML | Application configuration |
| Thiserror | Error handling |
| WireMock | HTTP client testing |

## Contributing

Contributions, bug reports, and feature suggestions are welcome.

If you find a bug or have an idea for improvement, feel free to open an issue or submit a pull request.

## License

This project is open-source. Add your preferred license here, for example MIT License, and include the corresponding `LICENSE` file in the repository.

---

**SSH Watch RS**  
Built with Rust 🦀