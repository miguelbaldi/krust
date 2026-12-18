---
outline: deep
---

# Contributing to KRust

This page covers how to contribute to the KRust project, including documentation improvements.

## Welcome

Thank you for your interest in contributing to KRust! This guide will help you get started.

## Code of Conduct

By participating in this project, you agree to abide by our code of conduct. Be respectful and inclusive.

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
- System information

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

## Setup

### Prerequisites

- Rust (latest stable version)
- Git
- Code editor (VS Code, Neovim, etc.)
- libcosmic (for development)

### Clone the Repository

```bash
git clone https://github.com/miguelbaldi/krust.git
cd krust
```

### Setup Development Environment

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install dependencies (Linux)
sudo apt-get install -y build-essential cmake libssl-dev

# Or (macOS)
brew install rust cmake
```

### Run Tests

```bash
# Run all tests
cargo test

# Run specific tests
cargo test --lib

# Run with verbose output
cargo test -- --nocapture
```

### Build Documentation

```bash
# Install Vitepress dependencies (in docs folder)
cd docs
npm install

# Start documentation server
cd .vitepress
npm run dev
```

The documentation will be available at `http://localhost:5173`.

## Documentation Guidelines

### File Structure

```
docs/
├── index.md              # Home page
├── getting-started.md    # Introduction
├── installation.md       # Installation guide
├── features.md           # Features overview
├── api-documentation.md  # API reference
├── troubleshooting.md    # Troubleshooting
├── contributing.md       # This file
└── ...                  # Additional pages
```

### Markdown Standards

1. **Use frontmatter** for page metadata
2. **Use consistent headings** (H1, H2, H3)
3. **Include code examples** with proper formatting
4. **Add links** to related pages
5. **Use tables** for structured data
6. **Include outlines** for navigation

### Example Documentation

```markdown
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

- [Features](./features)
- [External resource](https://example.com)
```

## Code Contribution Guidelines

### Rust Code Style

- Use `rustfmt` for formatting
- Follow Rust API guidelines
- Add documentation comments
- Write unit tests
- Use `cargo clippy` for linting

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
2. **Create a branch** for your changes
3. **Make your changes**
4. **Test** your changes
5. **Write tests** if applicable
6. **Update documentation** if needed
7. **Create a pull request**
8. **Wait for review**

### PR Checklist

- [ ] Code follows Rust best practices
- [ ] Tests pass (`cargo test`)
- [ ] Documentation updated
- [ ] Code formatted (`cargo fmt`)
- [ ] Lint passes (`cargo clippy`)
- [ ] Changes are necessary and focused
- [ ] PR description is clear

## Development Workflow

### Branching

```bash
# Create feature branch
git checkout -b feature/your-feature-name

# Make changes
# ...

# Commit changes
git commit -m "feat: add your feature"

# Push branch
git push origin feature/your-feature-name
```

### Testing

```bash
# Run tests
cargo test

# Run clippy
cargo clippy -- -D warnings

# Run fmt
cargo fmt
```

## Documentation Workflow

### Adding New Pages

1. Create new markdown file in `docs/`
2. Add frontmatter with metadata
3. Write content following guidelines
4. Update navigation in `index.md`
5. Test locally

### Updating Existing Pages

1. Make changes in existing file
2. Test changes locally
3. Ensure consistency
4. Update cross-references

### Testing Documentation

```bash
cd docs
npm install
npm run dev
```

Open browser to `http://localhost:5173` and verify:
- All links work
- Content renders correctly
- Navigation is complete
- No broken references

## Community

### Communication Channels

- **GitHub Issues**: Bug reports and feature requests
- **GitHub Discussions**: Questions and discussions
- **Email**: miguel@baldi.dev
- **Social Media**: Follow for updates

### Getting Help

- Check existing issues/discussions
- Read existing documentation
- Ask in community channels
- Provide detailed information

## Thank You

Your contributions make KRust better for everyone. Thank you for helping improve the project!

## Additional Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [libcosmic Documentation](https://libcosmic.pages.dev/)
- [Apache Kafka Documentation](https://kafka.apache.org/documentation/)
- [VitePress Documentation](https://vitepress.dev/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)

---

<div class="tip">
**Tip:** When contributing documentation, always test the changes locally to ensure they render correctly.
</div>
