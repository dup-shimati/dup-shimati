# Contributing to Dup Shimati

## Prerequisites

- Rust >= 1.80 (stable toolchain)
- Go >= 1.24
- JDK >= 21 LTS (for Kotlin destiny processor)
- Gradle >= 9.4

## Getting Started

```bash
# Build everything
make all

# Run all tests
make test

# Lint
make lint
```

## Build Order

Rust must build before Go (CGo links against `libnammu` and `libapsu`):

```bash
make rust       # Step 1: Rust workspace
make go         # Step 2: Go (depends on Rust)
make kotlin     # Step 3: Kotlin (independent)
```

## Code Style

### Rust
- Run `cargo clippy -- -D warnings` before committing
- All public APIs must have doc comments
- No `unsafe` outside FFI modules (`ffi.rs`)
- Use `thiserror` for error types
- Crypto paths must use constant-time comparisons

### Go
- Run `go vet ./...` before committing
- Use `slog` for structured logging
- Error messages should be lowercase, no trailing punctuation
- Test files must be in the same package

### Kotlin
- Follow standard Kotlin conventions
- Use coroutines for concurrent computation
- All physics calculations must carry `Fidelity` tags

## Testing

```bash
make test           # All tests
make test-race      # Go with race detector
make bench          # Benchmarks
make fuzz-parser    # Fuzz the Emesh parser (60s)
```

**Requirements for PRs**:
- All existing tests must pass
- New functionality must include tests
- Property-based tests for any codec or serialization logic
- No test should depend on external network access

## Pull Request Guidelines

1. Create a feature branch from `main`
2. Keep PRs focused - one logical change per PR
3. Write a clear description explaining **why**, not just what
4. Ensure CI passes before requesting review
5. Squash fixup commits before merge

## Commit Messages

Use conventional commits:

```
feat(apsu): add segment rotation for WAL files
fix(nammu): prevent timing leak in signature verification
docs: add Emesh tutorial with effect block examples
test(tiamat): add property tests for mutation operators
```

## Architecture Decisions

Major architectural changes should be discussed in a GitHub issue first. The project follows Sumerian cosmological naming conventions - see the README for the mapping. New components should follow this pattern.

## Reporting Issues

- Use the bug report template for defects
- Use the feature request template for enhancements
- For security vulnerabilities, see SECURITY.md
