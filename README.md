# KRust

[![License: GPL v3+](https://img.shields.io/badge/License-GPL%20v3%2B-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Build](https://img.shields.io/github/actions/workflow/status/miguelbaldi/krust/build.yml?branch=libcosmic&label=Build&style=flat)](https://github.com/miguelbaldi/krust/actions)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](https://www.rust-lang.org/tools/install)
[![Downloads](https://img.shields.io/badge/Downloads-Linux%20tarball%2C%20Windows%20installer-blue)](https://github.com/miguelbaldi/krust/releases)

A Kafka desktop client built with Rust and libcosmic.

## Features

- **Connections**: multiple Kafka connections with per-connection colors, SASL PLAINTEXT authentication, and configurable timeouts
- **Topics**: browse, create, delete, and refresh topics, with favourites, live search filtering, and one tab per connection
- **Messages**: fetch live from the broker or read from the local SQLite cache, with pagination, sorting, and search across values and headers
- **Message viewer**: inspect values (JSON payloads are pretty-printed) and headers; copy or resend selections
- **Sending**: send single or multiple messages with keys, headers, and partition choices
- **Caching**: per-topic cache settings (fetch mode, page size), a cache manager with disk usage, and one-click cache cleanup
- **Background tasks**: long-running operations report progress and can be cancelled from the task manager
- **COSMIC integration**: single-instance, GPU-accelerated rendering, and portal-based file pickers

## Data

Connections, topic caches, favourites, and settings live in `~/.local/share/KRust` — the same location across versions, so existing data carries over.

## Keyboard shortcuts

| Shortcut | Action |
| -------- | ------ |
| `Ctrl+E` | Settings |
| `Ctrl+N` | Add connection |
| `Ctrl+H` | About |
| `Ctrl+M` | Cache manager |
| `Ctrl+,` | Keyboard shortcuts |
| `Ctrl+A` | Select all messages |
| `Ctrl+Q` | Quit |

## Installation

A [justfile](./justfile) is included by default for the [casey/just][just] command runner.

- `just` builds the application with the default `just build-release` recipe
- `just run` builds and runs the application
- `just install` installs the project into the system
- `just vendor` creates a vendored tarball
- `just build-vendored` compiles with vendored dependencies from that tarball
- `just check` runs clippy on the project to check for linter warnings
- `just check-json` can be used by IDEs that support LSP
- `just test` runs the project's tests

## Translators

[Fluent][fluent] is used for localization of the software. Fluent's translation files are found in the [i18n directory](./i18n). New translations may copy the [English (en) localization](./i18n/en) of the project, rename `en` to the desired [ISO 639-1 language code][iso-codes], and then translations can be provided for each [message identifier][fluent-guide]. If no translation is necessary, the message may be omitted.

## Packaging

If packaging for a Linux distribution, vendor dependencies locally with the `vendor` rule, and build with the vendored sources using the `build-vendored` rule. When installing files, use the `rootdir` and `prefix` variables to change installation paths.

```sh
just vendor
just build-vendored
just rootdir=debian/krust prefix=/usr install
```

It is recommended to build a source tarball with the vendored dependencies, which can typically be done by running `just vendor` on the host system before it enters the build environment.

## Developers

Developers should install [rustup][rustup] and configure their editor to use [rust-analyzer][rust-analyzer].

License headers are managed with `licensure` (see [.licensure.yml](./.licensure.yml)); run `licensure --check --project` to verify them.

## License

KRust is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

See [COPYING](./COPYING) for the full license text.

[fluent]: https://projectfluent.org/
[fluent-guide]: https://projectfluent.org/fluent/guide/hello.html
[iso-codes]: https://en.wikipedia.org/wiki/List_of_ISO_639-1_codes
[just]: https://github.com/casey/just
[rustup]: https://rustup.rs/
[rust-analyzer]: https://rust-analyzer.github.io/
