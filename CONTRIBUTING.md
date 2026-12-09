# Contributing to Pulse

Thank you for your interest in contributing to Pulse!

## Architecture First

Before making changes, please review [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), which serves as the single source of truth for crate boundaries, dependencies, and development phases.

## Development Checks

Run these checks locally before submitting a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

## Crate Boundaries

Keep crate dependencies aligned with the dependency graph in `docs/ARCHITECTURE.md`:

- Library crates use `thiserror` for structured errors.
- Binary crates (`pulse-client`, `pulse-server`) use `anyhow` for error propagation and `tracing` for structured logging.
- Avoid introducing circular dependencies or bypassing `pulse-core` / `pulse-protocol`.

## Licensing

By contributing to Pulse, you agree that your contributions will be dual-licensed under **MIT OR Apache-2.0**.
