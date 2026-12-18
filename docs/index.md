---
layout: home
hero:
  name: "KRust"
  text: "Kafka Desktop Client"
  tagline: "A modern, high-performance Kafka client built with Rust and libcosmic"
  image: /images/icon.png
  imageAlt: "KRust logo"
features:
  - title: "Built with Rust"
    details: "Leveraging Rust for memory safety, performance, and reliability in a desktop application."
  - title: "libcosmic UI Framework"
    details: "GPU-accelerated interface (wgpu rendering) with a native look on the COSMIC desktop and beyond."
  - title: "Kafka Support"
    details: "Topic and message operations backed by rdkafka (librdkafka): live fetching, producing, and local caching."
  - title: "Localization Ready"
    details: "Fluent-based internationalization via i18n-embed. English today — translations are welcome."
  - title: "Native File Dialogs"
    details: "File pickers through the rfd crate: xdg-portal on Linux, native dialogs on Windows and macOS."
  - title: "Single Instance"
    details: "Automatic instance management prevents multiple copies of KRust from running simultaneously."
actions:
  - text: 'Get Started'
    link: /getting-started/
    theme: primary
  - text: 'Installation'
    link: /installation/
    theme: primary
  - text: 'Features'
    link: /features/
    theme: secondary
---

## Why KRust?

KRust is a modern Kafka client designed for developers and operations teams who need
a reliable, performant, and feature-rich tool for managing Kafka clusters.

Built with **Rust** and the **libcosmic** framework, KRust combines the safety and
performance of Rust with a clean, GPU-accelerated user interface.

Whether you're managing production Kafka clusters, developing with Kafka, or learning,
KRust provides the tools you need to work efficiently.

## Key Features

- **Connections** — multiple Kafka connections with per-connection colors, SASL PLAINTEXT authentication, and configurable timeouts
- **Topics** — browse, create, delete, and refresh topics, with favourites, live search filtering, and one tab per connection
- **Messages** — fetch live from the broker or read from the local SQLite cache, with pagination, sorting, and search across values and headers
- **Message viewer** — inspect values (JSON payloads are pretty-printed) and headers; copy or resend selections
- **Sending** — send single or multiple messages with keys, headers, and partition choices
- **Caching** — per-topic cache settings (fetch mode, page size), a cache manager with disk usage, and one-click cache cleanup
- **Background tasks** — long-running operations report progress and can be cancelled from the task manager

## Technical Details

KRust is built with:

- **Rust** — for memory safety and performance
- **libcosmic** — the UI framework, with GPU-accelerated wgpu rendering
- **rdkafka** — Kafka protocol implementation (librdkafka bindings)
- **rusqlite** — local SQLite cache for connections, topics, and messages
- **cosmic-text + syntect** — syntax-highlighted text rendering
- **tokio** — async runtime for Kafka I/O and background tasks
- **Fluent (i18n-embed)** — localization

## Platform Support

KRust is designed to work on multiple platforms:

- **Linux** — full support; the primary target, with automated Linux builds
- **Windows** — native installer built and published by CI
- **macOS** — planned for future releases; not packaged yet

## Getting Started

To start using KRust, first install it on your system. See the
[Installation](/installation) guide for detailed instructions.

Once installed, launch KRust from your system menu or command line,
connect to a Kafka cluster, and start exploring your topics and messages.

## Documentation

This documentation covers all aspects of KRust. Navigate to the
[Features](/features) page to learn more about capabilities,
or visit the [Installation](/installation) guide to set up KRust.
