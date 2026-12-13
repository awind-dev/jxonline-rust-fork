# jxonline-rust

A Rust reimplementation of **JX Online (Sword Heroes Fate / Võ Lâm Truyền Kỳ)** — including archive/asset decoders, a TCP game server with embedded Lua scripting, and a Bevy-based client.

## Workspace Layout

### Libraries (`crates/`)
- **`jx-pak`** — Reads Kingsoft XPack (`.pak`) archives, virtual path ID hashing, and UCL decompression.
- **`jx-data`** — Loads loose-disk JX data trees (INI, TAB tables, GBK text decoding, region obstacles, and VFS lookups).
- **`jx-spr`** — Decodes Kingsoft `.spr` sprite files into RGBA frames.

### Binaries (`bins/`)
- **`gameserver`** — 18 Hz tick TCP game server loading world/region data, obstacle grids, player tables, NPCs, combat, and NPC dialog/formula scripts via Lua 5.4 (with a Lua 4 compatibility prelude).
- **`client`** — Bevy 0.20 client featuring an INI-driven login screen, multithreaded region streaming, click/hold movement with obstacle collision, layered player & NPC sprite animations, Wuxia-styled HUD and NPC dialogs, and BGM/SFX audio playback.
- **`pak-unpack`** — Extracts a single virtual path from JX `.pak` archives.
- **`pak-export`** — Bulk-exports required server/client tables, maps, sprites, ground tiles, NPC/player assets, and audio into `data/`.

## Prerequisites

- Rust toolchain (edition 2021)
- Extracted game data under `data/server` and `data/client`
- **Runtime shared libraries (loaded via `dlopen` — no dev headers / `pkg-config` needed):**
  - **Linux**:
    - `gameserver`: `liblua5.4.so.0`
    - `client`: `libwayland-client` and `libpulse-simple.so.0` (falls back to `libasound.so.2`)
  - **macOS**:
    - `gameserver`: `lua@5.4` (`brew install lua@5.4`; loads `liblua.5.4.dylib` from Homebrew or `JX_LUA_LIB`)
    - `client`: native AppKit/Metal windowing and CoreAudio (`AudioToolbox.framework`) — no extra libraries required

> Note: The root `Cargo.toml` sets `[profile.dev.package."*"] opt-level = 2` so Bevy dependencies run at playable speeds during development while keeping workspace crates debuggable.

## Quick Start

### 1. Start the Game Server

```bash
cargo run -p gameserver -- [data/server] [port]
```

Defaults to `data/server` on port `6666`.

### 2. Start the Client

```bash
cargo run -p client -- [data/client] [host:port]
```

Optional environment variables:
- `JX_AUTOLOGIN=acct:pass` — Automatically log in on startup.
- `JX_SHOT=file.png` — Capture a screenshot and exit.

## Asset Tooling

Extract a single file from `.pak` archives:

```bash
cargo run -p pak-unpack -- --root /path/to/jx/Client [--list package.ini] [--out file] '\settings\...'
```

Export asset sets into `data/`:

```bash
cargo run -p pak-export -- [client|spr|ground|npc|player|audio]
```

Running `pak-export` without a subcommand performs the default server/client export.

## Testing

```bash
cargo test
```

## License

MIT
