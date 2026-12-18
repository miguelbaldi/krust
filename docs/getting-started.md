---
outline: deep
---

# Getting Started with KRust

Welcome to KRust! This guide will help you understand the basics and get you started
with managing Kafka clusters.

## What is KRust?

KRust is a modern, cross-platform Kafka client built with Rust and libcosmic. It provides
a comprehensive set of tools for working with Apache Kafka, including:

- Connection management
- Topic management (browse, create, delete, favourites, search)
- Live message fetching and local SQLite caching
- Message viewing and production
- Background task tracking with progress and cancellation

## Prerequisites

Before using KRust, ensure you have:

- **A running Kafka cluster** — you can use a local installation or connect to a remote cluster
- **Basic understanding of Kafka concepts** — topics, partitions, producers, consumers
- **At least one Kafka broker** available for connection

## Installation

See the [Installation](/installation) guide for detailed installation instructions for
your platform.

## First Steps

### 1. Launch KRust

Once installed, launch KRust from your application menu, or run the `krust` binary
from the installation directory (on Windows, `krust.exe`).

### 2. Add a Connection

1. Press `Ctrl+N` (or use the menu) to open the **Add Connection** dialog
2. Enter your Kafka broker address (e.g., `localhost:9092`)
3. Choose the security type: **PLAINTEXT** or **SASL_PLAINTEXT** (with username and
   password if required)
4. Optionally set a connection color and timeout
5. Save the connection

Each connection gets its own tab, and connections can be color-coded so you can tell
clusters apart at a glance.

### 3. Explore Your Topics

Once connected, you can:

- View all topics in the connection's tab
- Create new topics (name, partition count, replica count) or delete existing ones
- Mark topics as favourites
- Use live search filtering to find topics quickly
- Refresh the topic list from the broker

### 4. Fetch and View Messages

For each topic you can configure how messages are fetched:

- **Fetch mode**: All, Newest, Oldest, or From date/time
- **Page size** for pagination

Messages can be fetched live from the broker or read from the local SQLite cache.
The message viewer shows values and headers — JSON payloads are pretty-printed —
and you can copy or resend selections.

### 5. Send Messages

1. Open the **Send** dialog for a topic
2. Compose one or multiple messages
3. Optionally add a key, headers, and an explicit partition
   (leave the partition unset to use Kafka-standard "by key" partitioning)
4. Send — progress is reported in the task manager

## Common Tasks

### Creating a Topic

Use the **Create Topic** dialog: enter the topic name, the number of partitions, and
the replica count. The topic is created on the broker through the admin client.

### Searching Messages

Search across message **values**, **headers**, or both, with configurable sort column
and order, and page through results with pagination.

### Managing the Cache

Open the **Cache Manager** (`Ctrl+M`) to see cache disk usage per topic and clean up
caches in one click. Per-topic cache settings control the fetch mode and default page
size.

### Configuring KRust

Open **Settings** (`Ctrl+E`) to adjust the UI theme (System/Dark/Light), timestamp
format, default message sorting, worker thread count, and default connection timeout.

## Keyboard Shortcuts

| Shortcut  | Action                  |
| --------- | ----------------------- |
| `Ctrl+E`  | Settings                |
| `Ctrl+N`  | Add connection          |
| `Ctrl+H`  | About                   |
| `Ctrl+M`  | Cache manager           |
| `Ctrl+,`  | Keyboard shortcuts      |
| `Ctrl+A`  | Select all messages     |
| `Ctrl+Q`  | Quit                    |

Press `Ctrl+,` in the app to see the full, up-to-date list of shortcuts.

## Tips for New Users

1. **Start with a test cluster** — use a local Kafka installation for learning
2. **Color-code your connections** — per-connection colors make multi-cluster work safer
3. **Use the shortcuts dialog** — `Ctrl+,` lists every binding
4. **Check the settings** — configure your preferences for a better experience
5. **Read the docs** — each section of this site has detailed information

## Next Steps

Once you're comfortable with the basics:

- [Read about Features](/features) — learn about all capabilities
- [Check Installation](/installation) — install on your platform
- [Explore API](/api-documentation) — understand the underlying Rust API

## Support

If you encounter issues or have questions:

- Check the [Issues](https://github.com/miguelbaldi/krust/issues) on GitHub
- Review the [Troubleshooting](/troubleshooting) guide
- See the [Contributing](/contributing) guide

::: tip Pro Tip
KRust supports multiple connections simultaneously — each in its own tab, with its own
color. You can switch between different Kafka clusters easily.
:::
