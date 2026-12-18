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
     - Pre-built binaries (Linux, Windows, macOS)
     - Building from source
     - Docker
   - Platform-specific instructions
   - Verification steps
   - Troubleshooting

4. **features.md**
   - Connection management
   - Topic management
   - Message management
   - Consumer groups
   - Cluster information
   - Message viewer
   - Task management
   - Settings
   - Keyboard shortcuts
   - Performance and security

5. **api-documentation.md**
   - Repository module
   - Kafka module
   - Configuration module
   - UI module
   - Task management
   - Error types
   - Database schema
   - Usage examples

6. **troubleshooting.md**
   - Connection issues
   - UI issues
   - Performance issues
   - Data issues
   - Platform-specific issues
   - Configuration issues
   - Debugging tips
   - Common error messages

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
└── images/
    └── icon.png          # Project logo
```

## Vitepress Configuration

Located at `docs/.vitepress/config.mts`:

- **Title**: KRust
- **Description**: A Kafka desktop client built with Rust and libcosmic
- **Theme**: Catppuccin (Latte for light, Mocha for dark)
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
