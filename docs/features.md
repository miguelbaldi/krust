---
outline: deep
---

# Features

This page covers the features available in KRust.

## Overview

KRust provides a comprehensive set of features for managing Apache Kafka clusters:
connection management, topic browsing and administration, live message fetching with
a local SQLite cache, a rich message viewer, and multi-message production with
Kafka-standard partitioning.

## Connection Management

### Adding Connections

KRust allows you to manage multiple Kafka cluster connections:

1. Press `Ctrl+N` (or use the menu) to open the **Add Connection** dialog
2. Enter the broker address (e.g., `localhost:9092`)
3. Choose the security type and configure SASL credentials if required
4. Save the connection

### Connection Settings

Each connection can have:

- **Name and Broker Address**: unique name plus comma-separated broker list
- **Security Type**: `PLAINTEXT` or `SASL_PLAINTEXT`
- **SASL Credentials**: username and password for `SASL_PLAINTEXT`
- **Color**: a per-connection color so clusters are distinguishable at a glance
- **Timeout**: configurable connection timeout

::: info Note
SSL/TLS and SASL mechanisms beyond PLAIN (SCRAM, GSSAPI) are compiled into the
rdkafka backend on Linux but are not yet configurable from the connection dialog.
:::

### Multiple Connections

- Each connection is saved separately in the local database
- Each connection gets its own tab; no data is shared between connections
- Connections are color-coded in the UI

## Topic Management

### Browsing Topics

- List all topics for a connection, with live search filtering
- Mark topics as favourites
- Refresh the topic list from the broker
- One tab per connection

### Creating Topics

Use the **Create Topic** dialog to specify:

- **Topic Name**: unique identifier
- **Partition Count**: number of partitions
- **Replica Count**: replication factor

Topics are created on the broker through the Kafka admin client.

### Deleting Topics

1. Select the topic
2. Delete it from the topic actions
3. Confirm — the topic and its cached messages are removed

## Message Management

### Fetching Messages

Messages can be obtained in two ways:

- **Live**: fetched directly from the broker on demand
- **Cached**: read from a local SQLite database, one database per topic

Per-topic cache settings control:

- **Fetch Mode**: All, Newest, Oldest, From date/time, or Date/time interval
- **Page Size**: default number of messages per page

### Viewing Messages

- **Pagination**: page through large topics
- **Sorting**: configurable sort column and order
- **Search**: find messages by value and/or headers
- **Selection**: select rows and copy values (or all visible messages with `Ctrl+A`)

### Message Viewer

Inspect a selected message:

- **Value**: pretty-printed when the payload is JSON
- **Headers**: all message headers, key and value
- **Copy or Resend**: copy the value to the clipboard, or resend the message

### Sending Messages

The **Send** dialog supports:

- **Single or multiple messages** in one operation
- **Keys** per message
- **Headers** per message
- **Partition choice**: send to a **random** partition, use Kafka-standard **by
  key** partitioning (murmur2 hashing, identical to the Kafka client
  implementations), or target a **fixed partition** from the topic's partition list

Sending runs as a background task with progress reporting.

## Caching

- **Per-topic cache settings**: fetch mode, page size, last-updated tracking
- **Cache Manager** (`Ctrl+M`): disk usage per topic and one-click cleanup
- Cached messages live in per-topic SQLite databases under the cache directory
  (default `~/.local/share/KRust/cache`)

## Background Tasks

Long-running operations (message fetches, sends) run as background tasks:

- **Progress reporting**: throttled progress events keep the UI responsive
- **Cancellation**: tasks carry a cancellation token and can be cancelled from the
  task manager
- **Task types**: message fetching and message sending

## Appearance and Settings

Open Settings (`Ctrl+E`) to configure:

- **Theme**: System, Dark, or Light
- **Timestamps**: full timestamp format with milliseconds on/off
- **Default sorting**: column and order for message lists
- **Threads**: worker thread count
- **Default connection timeout**

Settings persist to `~/.local/share/KRust/settings.json`.

## Internationalization

KRust uses [Fluent](https://projectfluent.org/) for localization via `i18n-embed`:

- English is shipped today
- New translations can copy the `en` localization in the repository's `i18n`
  directory and provide translations for the project's message identifiers
  (see the repository README, "Translators")

## Keyboard Shortcuts

| Shortcut  | Action              |
| --------- | ------------------- |
| `Ctrl+E`  | Settings            |
| `Ctrl+N`  | Add connection      |
| `Ctrl+H`  | About               |
| `Ctrl+M`  | Cache manager       |
| `Ctrl+,`  | Keyboard shortcuts  |
| `Ctrl+A`  | Select all messages |
| `Ctrl+Q`  | Quit                |

`Ctrl+,` opens the in-app shortcuts dialog with the full list.

## Platform Support

### Linux

- Full support; the primary development target
- GPU-accelerated rendering via wgpu
- Portal-based (xdg-desktop-portal) file pickers
- Single-instance application behavior

### Windows

- Native installer (Inno Setup), built by CI
- Native file dialogs

### macOS

- Planned for future releases; not packaged yet

## Planned Features

Not implemented yet, but desired directions:

- [ ] SSL/TLS and extended SASL (SCRAM, GSSAPI) options in the connection dialog
- [ ] ACL management
- [ ] Schema Registry integration
- [ ] macOS packaging
- [ ] Real-time notifications
- [ ] Dashboard analytics

## Conclusion

KRust provides the tools you need to work efficiently with Kafka: fast topic
browsing, flexible message fetching with a local cache, a capable message viewer,
and reliable multi-message production.

For more information, see:

- [Installation](/installation)
- [Getting Started](/getting-started)
- [API Documentation](/api-documentation)
