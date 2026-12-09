# Pulse

> **A self-hostable, hybrid music streaming platform built entirely in Rust.**  
> *Think Apple Music aesthetics × Spotify features × Navidrome self-hosting — powered by pure Rust.*

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)

---

## Overview

Pulse is an open-source, local-first music player and self-hosted streaming server designed to work offline with local music libraries while seamlessly connecting to a self-hosted Pulse server for multi-device streaming, library synchronization, remote control, and shared listening.

- **Offline-first:** Play and organize local audio files without requiring any server.
- **Server-enhanced:** Optionally connect to `pulse-server` for Opus transcoding, bidirectional sync, multi-user accounts, and real-time WebSocket features.
- **Pure Rust stack:** GPUI desktop client, Symphonia decoding, CPAL audio output, Axum server, and SQLite persistence.

> See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the full architecture, crate dependency graph, audio pipeline, and development roadmap.

---

## Workspace Structure

```text
pulse/
├── Cargo.toml                  # Workspace root
├── crates/
│   ├── pulse-core/             # Shared domain types, error types, config
│   ├── pulse-protocol/         # API types, request/response models, WS messages
│   ├── pulse-audio/            # Playback, decoding, DSP pipeline
│   ├── pulse-database/         # SQLite schema, migrations, queries
│   ├── pulse-metadata/         # Tag reading, MusicBrainz, artwork fetching
│   ├── pulse-lyrics/           # LRC/ELRC parsing, word-sync, LRCLIB client
│   ├── pulse-sync/             # Library sync protocol, conflict resolution
│   ├── pulse-integrations/     # Discord RPC, MPRIS, SMTC, social sharing
│   ├── pulse-server/           # Axum server binary
│   └── pulse-client/           # GPUI desktop app binary
├── assets/                     # Icons, fonts, default themes
├── config/                     # Example configuration files
└── docs/                       # Architecture & design documentation
```

---

## Getting Started

### Prerequisites

- **Rust toolchain** (stable): [rustup.rs](https://rustup.rs/)

### Build & Check

```bash
# Check the entire workspace
cargo check --workspace

# Run tests across all crates
cargo test --workspace

# Run the desktop client stub
cargo run -p pulse-client

# Run the self-hosted server stub
cargo run -p pulse-server
```

---

## Configuration

Example TOML configuration files are available in [`config/`](config/):

- [`config/client.example.toml`](config/client.example.toml) — copy to `~/.config/pulse/client.toml` (Linux/macOS) or `%APPDATA%\pulse\client.toml` (Windows)
- [`config/server.example.toml`](config/server.example.toml) — copy to `~/.config/pulse/server.toml` or alongside the `pulse-server` binary

---

## Roadmap

Development is organized into four phases tracked in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#development-phases):

1. **Phase 1: Core Playback** — Workspace scaffold, domain types, Symphonia + CPAL playback, tag reading, SQLite schema, basic GPUI client, local folder scanning.
2. **Phase 2: Full UI & Library** — Apple Music-inspired UI, playlists & smart playlists, fuzzy search, gapless/crossfade/EQ/ReplayGain, themes, mini-player.
3. **Phase 3: Server & Sync** — Axum REST/WS API, JWT auth, transcoding tiers, library sync, offline caching, remote control, shared listening.
4. **Phase 4: Advanced Features** — Word-synced ELRC lyrics, Automix DJ engine, radio & discovery, MusicBrainz fingerprinting, Canvas backgrounds, Discord RPC, OS media controls.

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and review [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) before opening a pull request.

---

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
