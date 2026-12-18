---
outline: deep
---

# Installation

This guide covers installation of KRust on different platforms.

## System Requirements

### Minimum Requirements

- **Operating System**:
  - Linux (x86_64, aarch64)
  - Windows (x86_64, arm64)
  - macOS (future releases)
- **Rust** - For building from source
- **Kafka broker** - For testing/development

### Dependencies

#### Linux
- `libcosmic` development libraries
- `libssl-dev` - For SSL/TLS support
- `cmake` - For building rdkafka
- `gcc` or `clang` - For compilation

#### Windows
- Visual Studio 2019 or later (with C++ build tools)
- Windows SDK

## Installation Methods

### 1. Pre-built Binary (Recommended)

The easiest way to get started is using pre-built binaries.

#### Linux (Debian/Ubuntu)

```bash
# Using the provided script
curl -sS https://raw.githubusercontent.com/miguelbaldi/krust/main/fedora-dependencies.sh | bash

# Download and install
wget https://github.com/miguelbaldi/krust/releases/latest/download/krust-<version>.deb
sudo dpkg -i krust-*.deb
sudo apt-get install -f
```

#### Linux (RHEL/Fedora)

```bash
# Install dependencies
sudo dnf install gcc cmake libssl-devel

# Download and install
wget https://github.com/miguelbaldi/krust/releases/latest/download/krust-<version>.rpm
sudo rpm -ivh krust-*.rpm
```

#### Windows

```powershell
# Download from releases
$downloadUrl = "https://github.com/miguelbaldi/krust/releases/latest/download/krust-<version>.zip"
Invoke-WebRequest -Uri $downloadUrl -OutFile "krust.zip"

# Extract and run
Expand-Archive -Path krust.zip -DestinationPath .\krust
.\krust\krust.exe
```

#### macOS

```bash
# Download from releases
wget https://github.com/miguelbaldi/krust/releases/latest/download/krust-<version>.dmg

# Mount and install
hdiutil attach krust-*.dmg
# Drag to Applications folder
```

### 2. Build from Source

If you want to build KRust from source or need a custom build:

#### Prerequisites

**Linux:**
```bash
sudo apt-get install -y build-essential cmake libssl-dev pkg-config
```

**Windows:**
```powershell
# Install Visual Studio with C++ workload
# Install Windows SDK
```

**macOS:**
```bash
brew install rust cmake
```

#### Build Steps

1. **Clone the repository**
```bash
git clone https://github.com/miguelbaldi/krust.git
cd krust
```

2. **Install dependencies**
See platform-specific requirements above.

3. **Build the project**
```bash
cargo build --release
```

4. **Run the application**
```bash
./target/release/krust
```

5. **Create a package (Linux)**
```bash
cargo install --path . --features packaging
```

6. **Create a package (Windows)**
```bash
cargo install --path . --features packaging
```

### 3. Docker

KRust can also be run in a Docker container:

```bash
# Using the provided docker-compose
docker-compose -f docker-compose.yml up -d

# Or build and run manually
docker build -t krust .
docker run -d krust
```

## Platform-Specific Instructions

### Linux

#### Flatpak
```bash
# Add Flatpak repository
flatpak remote-add -f flathub https://flathub.org/repo/flathub.flatpakrepo

# Install KRust
flatpak install flathub com.miguelbaldi.KRust
```

#### Snap
```bash
# Install from Snap store
sudo snap install krust
```

### Windows

#### MSI Installer
Download the MSI installer from the [Releases page](https://github.com/miguelbaldi/krust/releases) and install.

#### Portable Version
Download the portable ZIP, extract, and run `krust.exe` directly.

### macOS

#### Homebrew
```bash
brew install krust
```

#### App Store
Available on the Mac App Store for future releases.

## Verification

After installation, verify KRust is working:

```bash
# Check version
krust --version

# Or if installed via cargo
cargo run --release
```

Expected output:
```
KRust version 0.1.0
A Kafka desktop client built with Rust and libcosmic
```

## Troubleshooting

### Common Issues

#### "Connection refused"
- Ensure the Kafka broker is running
- Check the broker address and port
- Verify network connectivity

#### Build fails
- Update Rust toolchain: `rustup update`
- Install missing dependencies
- Check system requirements

#### UI issues
- Ensure libcosmic libraries are installed
- Check for GPU acceleration support
- Restart the application

### Getting Help

- Check the [Issues](https://github.com/miguelbaldi/krust/issues) on GitHub
- Review build logs for error details
- Check system logs for runtime errors

## Updating

To update KRust:

### Manual Update
```bash
# Download latest release
wget https://github.com/miguelbaldi/krust/releases/latest/download/krust-<version>.deb
# Replace existing installation
sudo dpkg -i krust-*.deb
```

### Using Package Manager
```bash
# Debian/Ubuntu
sudo apt-get update
sudo apt-get upgrade krust

# RHEL/Fedora
sudo dnf update krust
```

### Git Update
```bash
cd krust
git pull
cargo build --release
```

## Uninstallation

### Linux (Debian/Ubuntu)
```bash
sudo apt-get remove krust
sudo apt-get autoremove
```

### Linux (RHEL/Fedora)
```bash
sudo dnf remove krust
```

### Windows
1. Uninstall from Settings > Apps
2. Or delete the installation directory

### macOS
1. Remove from Applications folder
2. Remove related files in ~/Library/Application Support

## Development Build

For developers who want to build with latest features:

```bash
# Clone repository
git clone https://github.com/miguelbaldi/krust.git
cd krust

# Build with cargo
cargo build --release

# Run from source
cargo run --release

# Build with debug symbols
cargo build
```

## Additional Resources

- [Features](./features) - Learn about KRust capabilities
- [Getting Started](./getting-started) - First steps guide
- [API Documentation](./api-documentation) - Technical API reference

---

<div class="tip">
**Tip:** After installation, configure your preferred settings in the Settings dialog to customize the experience.
</div>
