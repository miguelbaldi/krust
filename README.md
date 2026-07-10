# KRust

[![License: GPL v3](https://img.shields.io/badge/License-GPL%20v3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Linux Build](https://img.shields.io/badge/Linux-Build%20Status-green)](https://github.com/miguelbaldi/krust/actions)
[![Downloads](https://img.shields.io/badge/Downloads-AppImage%2C%20RPM%2C%20DEB%2C%20Windows-blue)](https://github.com/miguelbaldi/krust/releases)

A Kafka desktop client built with Rust, GTK4, and libadwaita.

## Features

- **Message Caching**: Local SQLite caching for offline message access
- **Message Sending**: Send messages to Kafka topics
- **Message Searching**: Full-text search across cached messages
- **Topic Management**: Create, list, and manage Kafka topics
- **Connection Management**: Multiple Kafka connections with SASL support
- **Cross-Platform**: Linux (AppImage, RPM, DEB) and Windows support

## Screenshot

![Main Window](doc/screenshots/main_window.png)

*Main window showing connections and message tabs*

## Quick Start

### Prerequisites

- Rust 1.90.0 or later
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

## Usage

### Adding a Connection

1. Click "Add connection" or use the menu
2. Configure:
   - Connection name
   - Bootstrap servers
   - Security type (plaintext or SASL)
   - SASL mechanism, username, password
   - Optional: color, timeout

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
- Optional: set message key, headers
- Messages are sent asynchronously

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

- **Language**: Rust 1.90.0+
- **UI Framework**: GTK4 with libadwaita
- **Reactive Framework**: Relm4
- **Kafka Client**: rdkafka
- **Database**: SQLite with rusqlite
- **Encryption**: Argon2id for password hashing
- **Async**: Tokio runtime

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

Copyright © 2024, Miguel A. Baldi Hörlle <miguel.horlle@gmail.com>
