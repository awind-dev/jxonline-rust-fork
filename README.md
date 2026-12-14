# jxonline-rust

A Rust reimplementation of **JX Online (Sword Heroes Fate / Võ Lâm Truyền Kỳ)** — including archive/asset decoders, a standalone RoleDB service (`goddess`), a login gateway & router (`bishop`), a TCP game server with embedded Lua scripting, and a Bevy-based client.

## Workspace Layout

### Libraries (`crates/`)
- **`jx-pak`** — Reads Kingsoft XPack (`.pak`) archives, virtual path ID hashing, and UCL decompression.
- **`jx-data`** — Loads loose-disk JX data trees (INI, TAB tables, GBK / UTF-8 BOM text decoding, region obstacles, and VFS lookups).
- **`jx-spr`** — Decodes Kingsoft `.spr` sprite files into RGBA frames.
- **`jx-role`** — Shared account/character schema (`TRoleData`-equivalent, Five-Elements starter builder), IEEE 802.3 CRC32 integrity verification, Goddess RPC protocol, and Bishop↔GameServer control protocol.

### Binaries (`bins/`)
- **`goddess`** — Standalone RoleDB server (default TCP port `5001`) storing accounts and characters as atomic JSON files under `data/roledb/` (max 3 roles/account, CRC32 check, TTL session locking, periodic snapshots).
- **`bishop`** — Standalone Login Gateway & GameServer router (default TCP port `5622` for clients, `5632` for GameServer links). Authenticates accounts and manages up to 3 characters per account (create/select/delete) via `goddess`, routes players by map ID and load to a registered `gameserver`, and issues single-use login handoff tokens.
- **`gameserver`** — 18 Hz tick TCP game server loading world/region data, obstacle grids, town safe zones, player tables, NPC patrol & combat, death/revive, ground loot drops with Five-Elements visible/hidden affixes, NPC dialog/quest/formula scripts via Lua 5.4 (with a Lua 4 compatibility prelude), `bishop` registration + token handoff, and `goddess` persistence (autosave + save-on-disconnect, falling back gracefully to RAM if offline).
- **`client`** — Bevy 0.20 client connecting through `bishop` by default with an INI-driven login screen, Wuxia Character Select / Create / Delete UI, seamless handoff to `gameserver`, multithreaded region streaming, click/hold movement with A* pathfinding on main map and minimap, Khinh Công leap, interpolated monsters, ground loot pickup, layered player & NPC sprite animations, Wuxia HUD (`[C]` Attributes, `[I]` Equipment & Bag with Five-Elements tooltips, `[S]` Skills, `[Tab]` Minimap, `[F2..F8]` Skill bar, `[M]` Mute), and BGM/SFX audio playback.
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

### One-Command Launch (`./start.sh`)

Start the full server cluster (`goddess` → `bishop` → `gameserver`) in a single command:

```bash
./start.sh            # Foreground server cluster (Ctrl+C to stop cleanly)
./start.sh --client   # Start all servers and launch the Bevy client (-c)
./start.sh -d         # Start all servers in the background (logs in logs/, PIDs in .run/)
./start.sh status     # Check daemon status and listening ports
./start.sh stop       # Stop background servers in reverse order
```

Optional environment variables: `JX_RELEASE=1` (release build), `JX_PUBLIC_HOST=127.0.0.1`, `JX_GODDESS_PORT=5001`, `JX_BISHOP_CLIENT_PORT=5622`, `JX_BISHOP_GS_PORT=5632`, `JX_GS_PORT=6666`.

### Manual Launch (Per Service)

#### 1. Start Goddess (RoleDB Server)

```bash
cargo run -p goddess -- [data/roledb] [port]
```

Defaults to `data/roledb` on port `5001` (env: `JX_GODDESS_DIR`, `JX_GODDESS_PORT`).

#### 2. Start Bishop (Login Gateway & Router)

```bash
cargo run -p bishop -- [client_port] [gs_port] [goddess_addr]
```

Defaults to client port `5622`, GameServer link port `5632`, connecting to `127.0.0.1:5001` (env: `JX_BISHOP_CLIENT_PORT`, `JX_BISHOP_GS_PORT`, `JX_GODDESS_ADDR`).

#### 3. Start the Game Server

```bash
cargo run -p gameserver -- [data/server] [port] [goddess_addr] [bishop_addr]
```

Defaults to `data/server` on port `6666`, connecting to Goddess at `127.0.0.1:5001` and Bishop at `127.0.0.1:5632` (env: `JX_GODDESS_ADDR`, `JX_BISHOP_ADDR`, `JX_PUBLIC_HOST`; pass `none` or `off` to disable either dependency).

#### 4. Start the Client

```bash
cargo run -p client -- [data/client] [host:port]
```

Connects to Bishop at `127.0.0.1:5622` by default (env: `JX_SERVER_ADDR`). Optional environment variables:
- `JX_AUTOLOGIN=acct:pass` — Automatically log in, pick/create a starter role, and enter game.
- `JX_OPEN_PANELS=1` / `JX_OPEN_INV=1` / `JX_SHOW_TIP=1` — Auto-open HUD/Inventory/Tooltip panels on enter.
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
