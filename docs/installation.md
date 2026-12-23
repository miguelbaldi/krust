---
outline: deep
---

# Installation

This guide covers installation of KRust on supported platforms.

## System Requirements

- **Operating System**:
  - Linux (x86_64) — primary target, full support
  - Windows (x86_64) — native installer
  - macOS — planned for future releases; not packaged yet
- **Rust stable** (see `rust-toolchain.toml`) — only for building from source
- **A Kafka broker** — for testing/development

## Pre-built Binaries (Nightly)

Automated builds are published to the
[GitHub Releases](https://github.com/miguelbaldi/krust/releases) page as the
**Nightly** pre-release (tag `nightly`, updated on every push to the main branch).
There are no stable versioned releases yet.

### Linux

Download the tarball for your architecture, extract it, and run the binary:

```bash
wget https://github.com/miguelbaldi/krust/releases/download/nightly/x86_64-nightly-x86_64-linux.tar.gz
tar xzf x86_64-nightly-x86_64-linux.tar.gz
./krust
```

### Windows

Download and run the installer:

```powershell
Invoke-WebRequest -Uri "https://github.com/miguelbaldi/krust/releases/download/nightly/krust-nightly-installer.exe" -OutFile "krust-installer.exe"
.\krust-installer.exe
```

The installer is built with Inno Setup; launch KRust from the Start menu afterwards.

## Build from Source

If you want the latest code or a custom build:

### Linux Dependencies

KRust's UI (libcosmic) and the rdkafka bindings need the following system packages
(the same list CI uses, see `.github/linux-deps.txt`):

```bash
sudo apt install -y \
  build-essential pkg-config cmake pkgconf \
  libdbus-1-dev libudev-dev \
  libxkbcommon-dev libxkbcommon-x11-dev \
  libfontconfig-dev libfreetype-dev libexpat1-dev \
  libasound2-dev libx11-xcb-dev \
  libsasl2-dev
```

`cmake` is required because rdkafka builds librdkafka from source.

### Windows Dependencies

Building on Windows uses the MSYS2 MINGW64 environment (as CI does):

```bash
pacman -S mingw-w64-x86_64-gcc mingw-w64-x86_64-cmake \
  mingw-w64-x86_64-perl mingw-w64-x86_64-openssl mingw-w64-x86_64-cyrus-sasl
```

### Build Steps

The repository includes a [justfile](https://github.com/miguelbaldi/krust/blob/main/justfile)
for the [just](https://github.com/casey/just) command runner:

```bash
git clone https://github.com/miguelbaldi/krust.git
cd krust

just build-release   # or: cargo build --release
just run             # build and run the application
```

Useful recipes:

| Recipe        | Action                          |
| ------------- | ------------------------------- |
| `just`        | Build the release binary        |
| `just run`    | Build and run                   |
| `just check`  | Clippy (linter warnings)        |
| `just test`   | Run the test suite              |
| `just install`| Install the project into the system |

The first build takes a while: rdkafka compiles librdkafka from source via CMake.

### Install to the System

```bash
just install
```

Packagers can override installation paths with the `rootdir` and `prefix`
variables (see the repository README).

## Verification

KRust is a GUI application without a `--version` command-line flag. To verify a
source build, run it:

```bash
./target/release/krust   # or: just run
```

The main window should open. Add a connection (`Ctrl+N`) and point it at a test
broker to confirm end-to-end operation.

## Where KRust Stores Data

All application data lives in `~/.local/share/KRust`:

| Path                                | Contents                                      |
| ----------------------------------- | --------------------------------------------- |
| `application.db`                    | Connections, topics, and topic cache settings |
| `cache/topic_<id>_<topic>.db`       | Per-topic cached messages (SQLite)            |
| `settings.json`                     | User settings                                 |
| `state.json`                        | Window state (size, maximized)                |

## Updating

### Nightly Build

Re-download the latest artifacts from the Nightly release, or update a source build:

```bash
cd krust
git pull
cargo build --release
```

### Source Builds

Use `just vendor` + `just build-vendored` to compile with vendored dependencies
(useful for reproducible/offline builds; see the repository README).

## Uninstallation

1. Remove the binary, or uninstall via Windows Settings > Apps
2. Optionally remove application data: `rm -rf ~/.local/share/KRust`

## Troubleshooting

If something goes wrong during installation or first run, see the
[Troubleshooting](/troubleshooting) guide.

::: tip Tip
After installation, open Settings (`Ctrl+E`) to configure your preferred theme,
timestamp format, and defaults.
:::

## Additional Resources

- [Features](/features) — learn about KRust capabilities
- [Getting Started](/getting-started) — first steps guide
- [API Documentation](/api-documentation) — technical API reference
