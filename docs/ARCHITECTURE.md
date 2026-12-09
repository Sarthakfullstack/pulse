# 🎵 Pulse — Architecture & Design Document

> **A self-hostable, hybrid music streaming platform built entirely in Rust.**
> *Think Apple Music aesthetics × Spotify features × Navidrome self-hosting — powered by pure Rust.*

---

## Vision

Pulse is a **production-grade, open-source music player and streaming server** that works beautifully offline with local files and optionally connects to a self-hosted server for multi-device sync, streaming, and social features. It's built entirely in Rust for performance, safety, and cross-platform native feel.

**License:** MIT OR Apache-2.0 (dual license, Rust ecosystem convention)

---

## Platform & UI

| Decision | Choice |
|---|---|
| **Target platforms** | Windows, macOS, Linux (desktop native) |
| **UI framework** | GPUI (Zed's GPU-accelerated framework) |
| **Design language** | Apple Music-inspired — clean, spacious, large album art — with a unique identity |
| **Theme** | Dark mode default, light mode toggle |
| **Rust toolchain** | Stable (latest) |

---

## Architecture Overview

```mermaid
flowchart TD
    subgraph Client["Pulse Desktop Client"]
        UI["GPUI UI Layer"]
        State["Client State Manager"]
        AE["Audio Engine"]
        DB_C["SQLite (Client)"]
        INT["Integrations"]
    end

    subgraph Server["Pulse Server (Self-Hosted)"]
        API["Axum REST API"]
        WS["WebSocket Gateway"]
        TC["Transcoder"]
        DB_S["SQLite (Server)"]
        AUTH["JWT Auth"]
    end

    UI --> State
    State --> AE
    State --> DB_C
    State --> INT
    State -->|REST + WS| API
    API --> AUTH
    API --> DB_S
    API --> TC
    WS --> DB_S

    INT -->|Discord RPC| Discord["Discord"]
    INT -->|MPRIS/SMTC| OS["OS Media Controls"]
```

### Hybrid Model
- **Offline-first:** Fully functional with local music files — no server required
- **Server-enhanced:** Connect to a self-hosted Pulse server for streaming, sync, multi-user, and social features
- **Graceful degradation:** If server goes down, client continues working with cached data

---

## Cargo Workspace Structure

```
pulse/
├── Cargo.toml                    # Workspace root
├── crates/
│   ├── pulse-core/               # Shared domain types, error types, config
│   ├── pulse-protocol/           # API types, request/response models, WS messages
│   ├── pulse-audio/              # Playback, decoding, DSP pipeline
│   ├── pulse-database/           # SQLite schema, migrations, queries
│   ├── pulse-metadata/           # Tag reading, MusicBrainz, artwork fetching
│   ├── pulse-lyrics/             # LRC/ELRC parsing, word-sync, LRCLIB client
│   ├── pulse-sync/               # Library sync protocol, conflict resolution
│   ├── pulse-integrations/       # Discord RPC, MPRIS, SMTC, social sharing
│   ├── pulse-server/             # Axum server binary
│   └── pulse-client/             # GPUI desktop app binary
├── assets/                       # Icons, fonts, default themes
├── config/                       # Example configuration files
└── docs/                         # Additional documentation
```

### Crate Dependency Graph

```mermaid
flowchart BT
    core["pulse-core"]
    proto["pulse-protocol"]
    audio["pulse-audio"]
    db["pulse-database"]
    meta["pulse-metadata"]
    lyrics["pulse-lyrics"]
    sync["pulse-sync"]
    integ["pulse-integrations"]
    server["pulse-server"]
    client["pulse-client"]

    proto --> core
    audio --> core
    db --> core
    meta --> core
    lyrics --> core
    sync --> core
    sync --> proto
    integ --> core
    server --> core
    server --> proto
    server --> db
    server --> meta
    server --> audio
    server --> sync
    client --> core
    client --> proto
    client --> audio
    client --> db
    client --> meta
    client --> lyrics
    client --> sync
    client --> integ
```

---

## Audio Engine (`pulse-audio`)

| Feature | Implementation |
|---|---|
| **Decoding** | Symphonia (pure Rust — MP3, FLAC, Ogg Vorbis, Opus, AAC/M4A, ALAC) |
| **Output** | CPAL (cross-platform audio output) |
| **Gapless playback** | Pre-decode next track, seamless buffer handoff |
| **Crossfade** | Configurable overlap with smooth gain curves |
| **Equalizer** | Multi-band parametric EQ (DSP in the audio pipeline) |
| **Volume normalization** | ReplayGain (track + album mode) |
| **Automix (DJ mode)** | BPM detection, key detection (Camelot), smart transition points, energy matching |

### Audio Pipeline

```mermaid
flowchart LR
    Decode["Symphonia\nDecoder"] --> Gain["ReplayGain\nNormalization"]
    Gain --> EQ["Equalizer\nDSP"]
    EQ --> Crossfade["Crossfade /\nAutomix Engine"]
    Crossfade --> Output["CPAL\nAudio Output"]
```

### Automix Engine
- **BPM Detection:** Onset detection + autocorrelation algorithm
- **Key Detection:** Chromagram analysis → Camelot wheel mapping
- **Smart Transitions:** Detect outro/intro boundaries, avoid cutting vocals
- **Energy Matching:** Analyze RMS energy levels, gradually build up or cool down

---

## Now-Playing Experience

| Feature | Details |
|---|---|
| **Full-screen view** | Large album art, track info, controls |
| **Word-synced lyrics** | Karaoke-style — individual words highlight as they're sung (ELRC format) |
| **Mini-player** | Compact floating window mode |
| **Artist info panel** | Bio, discography, related artists |
| **Canvas backgrounds** | Animated/video backgrounds behind album art (like Spotify Canvas) |
| **Social sharing** | Share currently playing track |
| **Discord Rich Presence** | Track + artist + album art + "Listen Along" button, user-togglable |

---

## Lyrics System (`pulse-lyrics`)

| Source | Priority |
|---|---|
| Embedded tags (USLT/SYLT in ID3, LYRICS in Vorbis) | 1st (highest) |
| .lrc / .elrc files alongside audio files | 2nd |
| LRCLIB API (free, open-source) | 3rd (fallback) |

### Sync Levels
- **Line-level:** Standard LRC format `[mm:ss.xx] Line of lyrics`
- **Word-level:** Enhanced LRC (ELRC) `[mm:ss.xx] <mm:ss.xx> Each <mm:ss.xx> word <mm:ss.xx> timed`

---

## Library Management

| Feature | Details |
|---|---|
| **Folder scanning** | Watch configured directories, auto-import new files |
| **Tag reading** | ID3v2 (MP3), Vorbis Comments (FLAC/Ogg), MP4 atoms (AAC/ALAC) |
| **MusicBrainz** | Acoustic fingerprinting (Chromaprint) for auto-identification and tagging |
| **Manual import** | Drag-and-drop or file picker |
| **Album art** | Extract embedded, fetch from MusicBrainz/Cover Art Archive, hi-res up to 3000×3000 |
| **Animated art** | Support for video/animated backgrounds (Canvas-style) |

### Supported Formats

| Format | Codec | Lossy/Lossless |
|---|---|---|
| MP3 | MPEG Layer III | Lossy |
| FLAC | Free Lossless Audio Codec | Lossless |
| OGG | Vorbis | Lossy |
| OPUS | Opus | Lossy |
| M4A | AAC | Lossy |
| M4A | ALAC | Lossless |

---

## Playlist Features

| Feature | Details |
|---|---|
| User-created playlists | Create, edit, reorder (drag-and-drop), delete |
| Smart playlists | Rule-based auto-playlists (e.g., "all jazz added this month", "top 50 most played") |
| Favorites / Liked Songs | One-tap like, dedicated view |
| Collaborative playlists | Multiple server users can add/remove tracks |
| M3U/PLS import | Import existing playlists |
| Play history | Full listening history with timestamps |
| Top tracks / stats | Most played tracks, artists, genres — listening statistics |
| Playlist covers | Auto-generated mosaic from track artwork |

---

## Search & Discovery

| Feature | Details |
|---|---|
| Full-text search | Across tracks, albums, artists, playlists |
| Fuzzy search | Handles typos using Levenshtein distance or similar |
| Instant results | Search-as-you-type with debounced queries |
| Genre/mood/decade browse | Category-based exploration |
| Radio mode | Endless queue from a seed track/artist/genre |
| Similar artists | "Fans also like" via hybrid recommendation engine |
| Discover feed | Surface unplayed/rarely-played tracks from your own library |

### Recommendation Engine (Hybrid)
1. **Local audio analysis:** BPM, key, energy, spectral features → similarity graph
2. **Metadata matching:** Genre, year, artist tags
3. **Optional Last.fm API:** Similar tracks/artists data enrichment

---

## Server Component (`pulse-server`)

| Feature | Details |
|---|---|
| **Framework** | Axum (Tokio-based) |
| **Database** | SQLite (via sqlx) |
| **Auth** | JWT (access + refresh tokens) |
| **API** | REST (JSON) + WebSocket for real-time |
| **Multi-user** | Full account management, user profiles |
| **Streaming** | On-the-fly transcoding with quality tiers |
| **Library sync** | Bidirectional sync between server and clients |
| **Offline support** | Download/cache tracks for offline playback |
| **Remote control** | Spotify Connect-style: control one device from another |
| **Shared listening** | Multiple users listen in sync (party mode) |

### Streaming Quality Tiers

| Tier | Bitrate | Codec |
|---|---|---|
| Low | 96 kbps | Opus |
| Normal | 160 kbps | Opus |
| High | 320 kbps | Opus |
| Lossless | Original | Passthrough |

---

## Client-Server Communication

```mermaid
sequenceDiagram
    participant C as Pulse Client
    participant S as Pulse Server

    C->>S: POST /auth/login (credentials)
    S-->>C: JWT access + refresh tokens

    C->>S: GET /library/tracks?page=1 (Bearer token)
    S-->>C: Track metadata (JSON)

    C->>S: GET /stream/{track_id}?quality=high (Bearer token)
    S-->>C: Audio stream (transcoded Opus)

    C->>S: WS /ws/connect (Bearer token)
    S-->>C: Real-time events (sync, remote control, shared listening)

    Note over C,S: WebSocket events: library_updated, playback_control,<br/>shared_session_sync, presence_update
```

---

## OS Integration (`pulse-integrations`)

| Platform | Feature |
|---|---|
| **Windows** | SMTC (System Media Transport Controls), media keys, file association |
| **macOS** | Now Playing info center, media keys, file association |
| **Linux** | MPRIS D-Bus interface, media keys, file association |
| **Discord** | Rich Presence: track + artist + album art + "Listen Along" button (toggleable) |

---

## Configuration

- **Format:** TOML (via `serde` + `toml`)
- **Client config:** `~/.config/pulse/client.toml` (Linux/macOS) / `%APPDATA%\pulse\client.toml` (Windows)
- **Server config:** `~/.config/pulse/server.toml` or alongside the server binary

### Example Client Config
```toml
[library]
music_dirs = ["~/Music", "/mnt/nas/music"]
scan_on_startup = true

[playback]
default_volume = 80
crossfade_duration_ms = 5000
gapless = true
replay_gain = "album"    # "track", "album", or "off"

[equalizer]
enabled = true
preset = "flat"          # or "bass_boost", "vocal", "custom"

[server]
url = "https://pulse.myserver.com"
auto_connect = true
streaming_quality = "high"  # "low", "normal", "high", "lossless"

[discord]
rich_presence = true
show_listen_along = true

[ui]
theme = "dark"           # "dark" or "light"
```

---

## Error Handling & Observability

| Concern | Approach |
|---|---|
| **Library errors** | `thiserror` — typed, structured errors per crate |
| **Binary errors** | `anyhow` — ergonomic error propagation in server/client |
| **Logging** | `tracing` + `tracing-subscriber` — structured, async-aware |
| **Spans** | Audio pipeline, API requests, sync operations |

---

## Testing Strategy

| Level | Approach |
|---|---|
| **Unit tests** | `#[test]` in each crate — domain logic, parsing, DSP math |
| **Integration tests** | Server API endpoints with test SQLite database |
| **Snapshot tests** | UI component rendering verification |

---

## Distribution

| Platform | Format |
|---|---|
| **Windows** | `.exe` / `.msi` installer |
| **macOS** | `.dmg` disk image |
| **Linux** | `.AppImage` universal package |
| **Release channel** | GitHub Releases with pre-built binaries |

---

## Development Phases

### Phase 1: Core Playback 🎵
> Get audio playing with a basic UI

- [ ] Cargo workspace setup (all 10 crates scaffolded)
- [ ] `pulse-core`: domain types, config, errors
- [ ] `pulse-audio`: Symphonia decoding + CPAL output, basic play/pause/seek
- [ ] `pulse-metadata`: ID3/Vorbis tag reading, embedded artwork extraction
- [ ] `pulse-database`: SQLite schema, track/album/artist tables
- [ ] `pulse-client`: GPUI window, basic now-playing view, library list
- [ ] Local folder scanning and import

### Phase 2: Full UI & Library ✨
> Make it beautiful and functional

- [ ] Apple Music-inspired UI with unique Pulse identity
- [ ] Full-screen now-playing with large album art
- [ ] Playlists (create, edit, reorder, delete)
- [ ] Smart playlists (rule engine)
- [ ] Favorites / Liked Songs
- [ ] Full-text fuzzy search with instant results
- [ ] Genre/mood/decade browsing
- [ ] Play history & listening statistics
- [ ] Dark/light theme toggle
- [ ] Mini-player mode
- [ ] Gapless playback, crossfade, EQ, ReplayGain

### Phase 3: Server & Sync 🌐
> Enable multi-device streaming

- [ ] `pulse-server`: Axum REST API + WebSocket
- [ ] JWT authentication (access + refresh tokens)
- [ ] Multi-user account management
- [ ] Audio streaming with on-the-fly transcoding (quality tiers)
- [ ] `pulse-sync`: Library sync protocol
- [ ] Offline mode (download/cache tracks)
- [ ] Remote control (Spotify Connect-style)
- [ ] Shared listening sessions

### Phase 4: Advanced Features 🚀
> The features that make Pulse special

- [ ] Word-synced lyrics (ELRC parser, LRCLIB integration, karaoke display)
- [ ] Automix engine (BPM detection, key detection, smart transitions, energy matching)
- [ ] Radio mode (hybrid recommendation engine)
- [ ] Similar artists / Discover feed
- [ ] MusicBrainz acoustic fingerprinting
- [ ] Canvas-style animated backgrounds
- [ ] Discord Rich Presence with Listen Along
- [ ] OS integration (SMTC, MPRIS, media keys, file association)
- [ ] Artist info panel (bio, discography)
- [ ] Social sharing
- [ ] Playlist cover art auto-generation
- [ ] MusicBrainz / Cover Art Archive artwork fetching

---

## Key Rust Dependencies (Planned)

| Crate | Purpose |
|---|---|
| `gpui` | GPU-accelerated desktop UI framework |
| `symphonia` | Pure Rust audio decoding |
| `cpal` | Cross-platform audio output |
| `axum` | Async web framework (server) |
| `tokio` | Async runtime |
| `sqlx` | Async SQLite driver |
| `serde` / `serde_json` | Serialization |
| `toml` | Config parsing |
| `thiserror` / `anyhow` | Error handling |
| `tracing` | Structured logging |
| `jsonwebtoken` | JWT auth |
| `tokio-tungstenite` | WebSocket |
| `lofty` | Audio tag reading (ID3, Vorbis, MP4) |
| `image` | Image processing (artwork) |
| `discord-rich-presence` | Discord RPC |

---

> [!IMPORTANT]
> This document is the **single source of truth** for Pulse's architecture.
> All implementation decisions should reference this document.
> Update it as decisions evolve.
