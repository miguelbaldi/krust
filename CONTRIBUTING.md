# Contributing to KRust

Thank you for your interest in contributing to KRust! This document provides guidelines for contributing to the project.

## Table of Contents

- [Introduction](#introduction)
- [Code of Conduct](#code-of-conduct)
- [How to Contribute](#how-to-contribute)
- [Development Setup](#development-setup)
- [Pull Request Guidelines](#pull-request-guidelines)
- [Commit Message Guidelines](#commit-message-guidelines)
- [Issue Reporting](#issue-reporting)
- [Security Considerations](#security-considerations)
- [Performance Guidelines](#performance-guidelines)

## Introduction

KRust is a Kafka desktop client built with Rust and libcosmic. We welcome contributions from developers of all skill levels.

## Code of Conduct

Please be respectful and inclusive in all interactions. We maintain a welcoming environment for contributors from all backgrounds.

## How to Contribute

### Reporting Bugs

When reporting a bug, please include:

1. **Description**: Clear description of the issue
2. **Steps to Reproduce**: Detailed steps to reproduce the bug
3. **Expected Behavior**: What you expected to happen
4. **Actual Behavior**: What actually happened
5. **Environment**: OS, Rust version, KRust version
6. **Logs**: Relevant error logs or stack traces

### Suggesting Features

When suggesting a feature, please include:

1. **Problem**: What problem does this feature solve?
2. **Solution**: How does this feature work?
3. **Alternatives**: Are there alternative solutions?
4. **Benefits**: What are the benefits of this feature?

### Code Contributions

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/your-feature-name`)
3. Make your changes
4. Test your changes thoroughly
5. Submit a pull request

## Development Setup

### Prerequisites

- Rust stable (see `rust-toolchain.toml`)
- Required system dependencies (see [README.md](README.md))

### Getting Started

```bash
# Clone the repository
git clone https://github.com/miguelbaldi/krust.git
cd krust

# Install dependencies
cargo build

# Run the application
cargo run
```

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

Formatting and linting are enforced by CI — run both checks before submitting:

```bash
# Format all code (CI checks with nightly rustfmt)
cargo +nightly fmt --all

# Verify formatting without modifying files (what CI runs)
cargo +nightly fmt --all -- --check

# Lint — CI runs clippy with -D warnings: any warning fails the build
cargo clippy --locked --profile ci --workspace --all-targets -- -D warnings

# Or via the justfile
just check
```

**Rules:**

- **Always run `cargo +nightly fmt --all`** before committing or presenting a
  change — never leave formatting for CI to catch. Install the toolchain with
  `rustup toolchain install nightly` if you do not have it.
- **Clippy must be warning-free**, not just error-free. Fix every warning
  before you finish — `cargo clippy --fix` applies suggestions
  automatically. CI runs clippy with `-D warnings`, so a single warning fails
  the build.

## Pull Request Guidelines

### Checklist

Before submitting a pull request, ensure:

- [ ] Code follows the existing code style
- [ ] All tests pass (`cargo test`)
- [ ] Code is formatted (`cargo +nightly fmt --all -- --check`)
- [ ] No clippy warnings (`cargo clippy --all-targets -- -D warnings`)
- [ ] Documentation is updated if needed
- [ ] Changes are committed with clear commit messages
- [ ] No sensitive information (passwords, API keys) is committed

### Branch Naming

Use descriptive branch names:

- `feature/your-feature-name` for new features
- `bugfix/issue-number-description` for bug fixes
- `docs/your-docs-change` for documentation changes
- `refactor/your-refactor-change` for code refactoring

### Pull Request Description

Include:

1. **Problem**: What problem does this PR solve?
2. **Solution**: How does this PR solve the problem?
3. **Testing**: How was this tested?
4. **Screenshots**: Relevant screenshots (if applicable)
5. **Breaking Changes**: Any breaking changes?

## Commit Message Guidelines

### Format

```
<subject>

<body>
```

### Examples

```text
Add topic copy context menus and search field improvements

  - Tab bar and topics table right-click menus copy the topic name
  - Search fields get a clear button; cached list refetches on clear
```

```text
Fix interval fetch bounds and cached message clearing

  - Sentinel offsets fall back to the per-partition high watermark
  - Consumer upper bound is now exclusive, empty intervals cache nothing
```

### Guidelines

- Subject in imperative mood ("Add" not "Added" or "Adding")
- Capitalize the subject line
- Do not end the subject line with a period
- Keep the subject concise (72 characters or fewer)
- Use the body to explain what and why, not how
- Body bullets use a two-space indent before the dash (`  - `), one short
  line per bullet
- No line over 120 columns — wrap long bullets with a 4-space continuation
  indent

## Issue Reporting

### Bug Reports

Please create an issue on GitHub with:

- Clear title and description
- Steps to reproduce
- Expected vs actual behavior
- Environment details
- Error logs if available

### Feature Requests

Please create an issue with:

- Problem statement
- Proposed solution
- Alternative solutions considered
- Benefits and use cases

## Security Considerations

### Vulnerability Reporting

If you discover a security vulnerability, please do NOT create a public issue. Instead:

1. Email the maintainer directly
2. Provide detailed information about the vulnerability
3. Allow time for assessment and remediation before disclosure

### Best Practices

- Never commit secrets or API keys
- Use environment variables for sensitive data
- Follow secure coding practices
- Validate all user inputs
- Use parameterized queries for database operations

## Performance Guidelines

### Code Performance

- Use appropriate data structures
- Minimize unnecessary allocations
- Use async/await for I/O operations
- Profile before optimizing

### Testing Performance

- Write efficient tests
- Use test fixtures appropriately
- Avoid unnecessary test data duplication
- Profile test performance

### Memory Usage

- Monitor memory usage during development
- Use tools like `cargo flamegraph` for profiling
- Clean up resources properly
- Avoid memory leaks

## Additional Resources

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Rust Style Guide](https://github.com/rust-lang/rfcs/blob/master/text/1578-style-guide.md)
- [libcosmic](https://github.com/pop-os/libcosmic)
- [iced](https://github.com/iced-rs/iced)

## Questions?

If you have questions, please:

1. Check existing issues and documentation
2. Create a discussion on GitHub
3. Contact the maintainer

Thank you for contributing to KRust! 🎉
