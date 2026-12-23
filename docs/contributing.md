---
outline: deep
---

# Contributing to KRust

This page covers how to contribute to the KRust project, including documentation
improvements. The repository also ships a
[CONTRIBUTING.md](https://github.com/miguelbaldi/krust/blob/main/CONTRIBUTING.md)
with commit message conventions and further guidelines.

## Welcome

Thank you for your interest in contributing to KRust! This guide will help you get
started.

## Code of Conduct

By participating in this project, you agree to abide by our code of conduct. Be
respectful and inclusive.

## Ways to Contribute

### Documentation Improvements

Documentation is a vital part of KRust. You can help by:

- **Fixing typos and grammar errors**
- **Improving existing documentation**
- **Adding new documentation**
- **Updating examples**
- **Improving navigation**

### Bug Reports

Report bugs with:

- Clear description of the issue
- Steps to reproduce
- Expected vs actual behavior
- Screenshots if applicable
- System information (OS, KRust version, logs with `RUST_LOG=debug`)

### Feature Requests

Suggest new features with:

- Detailed description
- Use case or motivation
- Potential implementation approach

### Code Contributions

Contribute code by:

- Following Rust best practices
- Writing unit tests
- Adding documentation
- Following the project structure

### Translations

KRust is localized with Fluent. Copy the `en` directory in `i18n/` to your ISO
639-1 language code and provide translations for the message identifiers (see the
repository README, "Translators").

## Setup

### Prerequisites

- Rust stable (see `rust-toolchain.toml`)
- Git
- Code editor (VS Code, Neovim, etc.)
- System dependencies for your platform (see
  [Installation](/installation#linux-dependencies)); libcosmic is fetched from
  git by cargo — no manual install needed

### Clone the Repository

```bash
git clone https://github.com/miguelbaldi/krust.git
cd krust
```

### Run Tests and Checks

```bash
# Run all tests
cargo test

# Clippy (CI runs this with -D warnings)
cargo clippy --locked --profile ci --workspace --all-targets -- -D warnings

# Or via the justfile
just check
just test
```

### Build and Run

```bash
just run             # build and run the application
just build-release   # release binary only
```

## Documentation Guidelines

This site is built with [VitePress](https://vitepress.dev/) and lives in `docs/`.

### File Structure

```
docs/
├── index.md                 # Home page
├── getting-started.md       # Introduction
├── installation.md          # Installation guide
├── features.md              # Features overview
├── api-documentation.md     # API reference
├── troubleshooting.md       # Troubleshooting
├── contributing.md          # This file
├── public/
│   └── images/
│       └── icon.png         # Project logo (served at /images/icon.png)
└── .vitepress/
    ├── config.mts           # Site config: nav, sidebar, search
    └── theme/
        └── index.ts         # Theme (Catppuccin Mocha mauve accent)
```

### Markdown Standards

1. **Use frontmatter** for page metadata (`outline: deep` for content pages)
2. **Use consistent headings** (one H1, then H2/H3)
3. **Include code examples** with the language tag on every fence
4. **Link to other pages** with absolute paths (`/installation/`), not relative ones
5. **Use tables** for structured data
6. **Use VitePress containers** (`::: tip`, `::: warning`, `::: info`,
   `::: details`) instead of hand-rolled HTML

### Example Documentation

````markdown
---
outline: deep
---

# Page Title

## Section Title

Content here with examples:

```rust
// Code example
let example = "code";
```

## More Sections

More content here.

## Links

- [Features](/features)
- [External resource](https://example.com)
````

### Running the Docs Site Locally

```bash
cd docs
npm install        # or: bun install
npm run docs:dev   # or: bun run docs:dev
```

The documentation will be available at `http://localhost:5173`.

To produce a production build:

```bash
npm run docs:build
npm run docs:preview
```

### Adding New Pages

1. Create the markdown file in `docs/`
2. Add frontmatter with metadata
3. Write content following the guidelines above
4. Add the page to `nav` and `sidebar` in `docs/.vitepress/config.mts`
5. Test locally with `docs:dev` and check for dead links (`docs:build` fails on
   them)

### Updating Existing Pages

1. Make changes in the file
2. Test changes locally
3. Ensure consistency with the rest of the site
4. Update cross-references

## Code Contribution Guidelines

### Rust Code Style

- Use `cargo +nightly fmt` for formatting (CI checks it)
- Follow Rust API guidelines
- Add documentation comments
- Write unit tests
- Keep `cargo clippy -- -D warnings` clean (CI enforces it)

### Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        // Test implementation
        assert!(true);
    }
}
```

## Pull Request Process

1. **Fork** the repository
2. **Create a branch** for your changes (`feature/your-feature`,
   `docs/your-docs-change`, …)
3. **Make your changes**
4. **Test your changes** (`cargo test`, `just check`)
5. **Write tests** if applicable
6. **Update documentation** if needed
7. **Create a pull request**
8. **Wait for review**

### PR Checklist

- [ ] Code follows Rust best practices
- [ ] Tests pass (`cargo test`)
- [ ] Clippy is clean (`cargo clippy -- -D warnings`)
- [ ] Formatted (`cargo +nightly fmt --all -- --check`)
- [ ] Documentation updated if behavior changed
- [ ] Changes are necessary and focused
- [ ] PR description is clear

## Community

### Communication Channels

- **GitHub Issues**: bug reports and feature requests
- **Email**: miguel@baldi.dev

## Thank You

Your contributions make KRust better for everyone. Thank you for helping improve the
project!

## Additional Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [libcosmic](https://github.com/pop-os/libcosmic)
- [Apache Kafka Documentation](https://kafka.apache.org/documentation/)
- [VitePress Documentation](https://vitepress.dev/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)

::: tip
When contributing documentation, always test the changes locally to ensure they
render correctly.
:::
