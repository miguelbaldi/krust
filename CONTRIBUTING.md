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

KRust is a Kafka desktop client built with Rust, GTK4, and libadwaita. We welcome contributions from developers of all skill levels.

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

- Rust 1.92 or later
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

```bash
# Check code style
cargo fmt --check

# Run clippy linter
cargo clippy -- -D warnings

# Fix formatting
cargo fmt
```

## Pull Request Guidelines

### Checklist

Before submitting a pull request, ensure:

- [ ] Code follows the existing code style
- [ ] All tests pass (`cargo test`)
- [ ] Code is formatted (`cargo fmt`)
- [ ] No clippy warnings (`cargo clippy -- -D warnings`)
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

We follow [Conventional Commits](https://www.conventionalcommits.org/).

### Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

- `feat`: A new feature
- `fix`: A bug fix
- `docs`: Documentation only changes
- `style`: Changes that do not affect the meaning of the code
- `refactor`: A code change that neither fixes a bug nor adds a feature
- `perf`: A code change that improves performance
- `test`: Adding missing tests or correcting existing tests
- `build`: Changes that affect the build system or external dependencies
- `ci`: Changes to CI configuration files and scripts
- `chore`: Other changes that don't modify source or test files

### Examples

```bash
feat(connections): add SASL SCRAM-SHA-512 support

Implement support for SCRAM-SHA-512 authentication mechanism
for Kafka connections.

- Added SCRAM-SHA-512 configuration option
- Updated authentication flow
- Added tests for new mechanism

Closes #123
```

```bash
fix(cache): resolve corrupted cache issue

Fixed issue where cache could become corrupted after
sudden application termination.

- Added transaction rollback on error
- Implemented cache recovery on startup

Fixes #456
```

### Guidelines

- Use imperative mood in subject line ("add" not "added")
- Limit subject line to 50 characters
- Capitalize the subject line
- Do not end the subject line with a period
- Use the body to explain what and why, not how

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
- [Relm4 Documentation](https://aaronerhardt.github.io/relm4-book/)
- [GTK4 Documentation](https://docs.gtk.org/gtk4/)

## Questions?

If you have questions, please:

1. Check existing issues and documentation
2. Create a discussion on GitHub
3. Contact the maintainer

Thank you for contributing to KRust! 🎉
