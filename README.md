# KRust

[![License: GPL v3](https://img.shields.io/badge/License-GPL%20v3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Linux Build](https://img.shields.io/github/actions/workflow/status/miguelbaldi/krust/build_and_publish.yml?branch=main&label=Linux%20Build&style=flat)](https://github.com/miguelbaldi/krust/actions)
[![Rust](https://img.shields.io/badge/Rust-1.92+-orange.svg)](https://www.rust-lang.org/tools/install)
[![Downloads](https://img.shields.io/badge/Downloads-AppImage%2C%20RPM%2C%20DEB%2C%20Windows-blue)](https://github.com/miguelbaldi/krust/releases)

A Kafka desktop client built with Rust, GTK4, and libadwaita.

## Screenshot

<div align="center">
  <img src="https://placehold.co/800x500/1a1a2e/00ff88?text=KRust+Main+Window&font=roboto" alt="KRust Main Window" width="800">
  <p style="font-size: 0.9em; color: #888;">Main window with connections, topics, and messages tabs</p>
</div>

## Features

- **Message Caching**: Local SQLite caching for offline message access
- **Message Sending**: Send messages to Kafka topics with keys and headers
- **Message Searching**: Full-text search across cached messages
- **Message Headers**: View and send message headers with payloads
- **Topic Management**: Create, list, and manage Kafka topics
- **Connection Management**: Multiple Kafka connections with SASL/PLAIN/SCRAM/GSSAPI support
- **Cross-Platform**: Linux (AppImage, RPM, DEB) and Windows support

## Quick Start

### Prerequisites

- Rust 1.92 or later
- System dependencies (see below)

### Build and Run

```bash
cargo run
```

### Pre-built Binaries

Download releases for your platform:

- Linux: AppImage, RPM, DEB packages
- Windows: Installer or portable ZIP
- [Releases page](https://github.com/miguelbaldi/krust/releases)

## Installation

### From Source

```bash
# Install system dependencies

# Arch Linux
pacman -Syu gtk4 libadwaita gtksourceview5 libsasl openssl

# Fedora
dnf install cyrus-sasl-devel openssl-devel cmake glib2-devel gtk4-devel libadwaita-devel gtksourceview5-devel

# Ubuntu
apt install libsasl2-2 libgtksourceview-5-0 libadwaita-1-0 libssl3t64

# Build and install
cargo build --release
sudo cp target/release/krust /usr/local/bin/
```

### Using Docker

```bash
docker compose up
```

## Usage

### Adding a Connection

1. Click "Add connection" or use the menu
2. Configure:
   - Connection name
   - Bootstrap servers
   - Security type (plaintext or SASL)
   - SASL mechanism, username, password
   - Optional: color, timeout

### Supported SASL Mechanisms

- **PLAIN**: Simple username/password authentication
- **SCRAM-SHA-256**: Salted Challenge Response Authentication
- **SCRAM-SHA-512**: Stronger SCRAM variant
- **GSSAPI**: Kerberos authentication (requires `cyrus-sasl-gssapi`)

### Viewing Messages

1. Select a connection
2. Choose a topic
3. Click on a partition
4. View messages with headers, keys, and payloads
5. Use search to filter messages

### Caching Messages

- Select fetch mode: All, Newest, Oldest, or From Timestamp
- Messages are cached locally in SQLite
- View cached messages offline
- Cache settings are saved per topic

### Sending Messages

- Use the "Send" dialog
- Select topic and partition
- Enter message value
- Optional: set message key and headers
- Messages are sent asynchronously

## Configuration

### Settings

- **Threads**: Number of worker threads for message caching (default: 4)
- **Connection Timeout**: Default timeout for Kafka connections (default: 5s)
- **Cache Directory**: Location for cached messages
- **Timestamp Format**: Full timestamp with milliseconds option
- **Message Sorting**: Sort by offset, partition, key, or timestamp
- **Sort Order**: Ascending or descending

### Environment Variables

- `GSK_RENDERER`: Graphics renderer (default: "gl")

### Keyboard Shortcuts

- **Ctrl+Q**: Quit application
- **Ctrl+E**: Edit settings
- **Ctrl+N**: Add new connection
- **Ctrl+H**: Show about dialog
- **Ctrl+M**: Open cache manager
- **Ctrl+,**: Show shortcuts help

## Development

### Building

```bash
# Debug build
cargo run

# Release build
cargo build --release

# Specific target
cargo build --release --target x86_64-unknown-linux-musl
```

### Testing

```bash
# Run all tests
cargo test

# Run with test name filter
cargo test test_name

# Run tests with output
cargo test -- --nocapture
```

### Code Quality

```bash
# Check code style
cargo fmt --check

# Run clippy linter
cargo clippy -- -D warnings

# Fix formatting
cargo fmt
```

### Debugging

```bash
# Enable debug logging
RUST_LOG=krust=debug cargo run

# Enable trace logging
RUST_LOG=krust=trace cargo run

# View logs in real-time
cargo run -- -v
```

## Troubleshooting

### Connection Errors

- **"Connection refused"**: Ensure Kafka broker is running and accessible
- **"Authentication failed"**: Verify SASL credentials and mechanism
- **"SSL handshake failed"**: Check SSL certificate validity

### Cache Issues

- **Corrupted cache**: Clear cache in Settings → Cache Manager
- **Cache full**: Increase cache size or delete old messages

### SASL Authentication

- **"SASL authentication failed"**: Verify SASL mechanism matches broker configuration
- **"GSSAPI error"**: Install `cyrus-sasl-gssapi` and configure Kerberos

### Common Errors

- **"Failed to initialize database"**: Check write permissions in data directory
- **"Renderer not available"**: Set `GSK_RENDERER=gl` environment variable
- **"No display found"**: Ensure X11/Wayland display is available

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Main Application                     │
│  ┌─────────────┐ ┌──────────────┐ ┌─────────────────┐   │
│  │ Connections │ │   Topics     │ │    Messages     │   │
│  │             │ │              │ │                 │   │
│  └─────────────┘ └──────────────┘ └─────────────────┘   │
└─────────────────────────────────────────────────────────┘
                               │
                               ▼
┌─────────────────────────────────────────────────────────┐
│                  Backend Layer                          │
│  ┌─────────────┐ ┌──────────────┐ ┌─────────────────┐   │
│  │ Repository  │ │   Kafka      │ │   Settings      │   │
│  │ (SQLite)    │ │ (rdkafka)    │ │    (JSON)       │   │
│  └─────────────┘ └──────────────┘ └─────────────────┘   │
└─────────────────────────────────────────────────────────┘
```

## Technology Stack

- **Language**: Rust 1.92+
- **UI Framework**: GTK4 with libadwaita
- **Reactive Framework**: Relm4
- **Kafka Client**: rdkafka
- **Database**: SQLite with rusqlite
- **Encryption**: Argon2id for password hashing
- **Async**: Tokio runtime
- **Logging**: tracing/tree

## License

This project is licensed under the GNU General Public License v3.0 or later.

See [COPYING](COPYING) for details.

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Write tests for your changes
4. Submit a pull request

See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

## Acknowledgments

- [GTK4](https://gtk.org/) - Widget toolkit
- [libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/) - Default GNOME theme
- [Relm4](https://aaronerhardt.github.io/relm4-book/) - Reactive UI framework
- [rdkafka](https://docs.rs/rdkafka/) - Rust Kafka client
- [rusqlite](https://docs.rs/rusqlite/) - SQLite binding

---

Copyright © 2024, Miguel A. Baldi Hörlle <miguel@baldi.dev>
