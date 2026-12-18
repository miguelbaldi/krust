# KRust Documentation Summary

This document summarizes the documentation structure for the KRust project.

## Documentation Overview

KRust documentation is built with Vitepress and provides comprehensive guides for users and developers.

### Documentation Pages

1. **index.md** (Home)
   - Project introduction
   - Key features overview
   - Platform support information
   - Quick links to other documentation

2. **getting-started.md**
   - What is KRust
   - Prerequisites
   - First steps guide
   - Common tasks
   - Keyboard shortcuts
   - Tips for new users

3. **installation.md**
   - System requirements
   - Installation methods:
     - Nightly pre-built binaries (Linux tarball, Windows installer)
     - Building from source (justfile, system dependencies)
   - Data location and verification
   - Updating and uninstallation

4. **features.md**
   - Connection management
   - Topic management
   - Message management (live fetch and SQLite cache)
   - Message viewer
   - Sending messages (keys, headers, by-key partitioning)
   - Caching and the cache manager
   - Background tasks
   - Appearance and settings
   - Internationalization
   - Keyboard shortcuts
   - Platform support and planned features

5. **api-documentation.md**
   - Module map and storage layout
   - Repository (application.db)
   - MessagesRepository (per-topic message databases)
   - Data structures
   - KafkaBackend
   - Settings and State
   - ExternalError
   - Background tasks
   - Database schema
   - Usage examples and testing

6. **troubleshooting.md**
   - Connection issues
   - UI issues
   - Cache and data issues
   - Performance issues
   - Data locations and inspection
   - Debug logging (RUST_LOG)
   - Platform-specific notes
   - Common error messages and maintenance

7. **contributing.md**
   - Ways to contribute
   - Setup instructions
   - Documentation guidelines
   - Code contribution guidelines
   - Pull request process
   - Development workflow

## File Structure

```
docs/
├── index.md              # Home page
├── getting-started.md    # Introduction
├── installation.md       # Installation guide
├── features.md           # Features overview
├── api-documentation.md  # API reference
├── troubleshooting.md    # Troubleshooting
├── contributing.md       # Contributing guide
├── public/
│   └── images/
│       └── icon.png      # Project logo
└── .vitepress/
    └── (config, theme)
```

## Vitepress Configuration

Located at `docs/.vitepress/config.mts`:

- **Title**: KRust
- **Description**: A Kafka desktop client built with Rust and libcosmic
- **Theme**: Catppuccin Mocha (mauve accent), applied in `.vitepress/theme/index.ts`
- **Navigation**: English menu with 7 sections
- **Sidebar**: Organized into 3 groups (Getting Started, Features, Support)
- **Search**: Local search enabled

## Previewing Documentation

```bash
cd docs
bun run docs:dev
```

The documentation will be available at `http://localhost:5173`.

## Key Features

- Syntax highlighting with Shiki
- Custom containers (info, tip, warning, danger, details)
- Code examples with Rust code
- Platform-specific installation guides
- Comprehensive API documentation
- Troubleshooting guides
- Contribution guidelines

## License

Documentation is provided under the same license as the KRust project (GPL-3.0-or-later).

## Maintenance

When updating documentation:
1. Keep content consistent across pages
2. Test locally before committing
3. Update cross-references
4. Verify all links work
5. Check for broken images or resources
