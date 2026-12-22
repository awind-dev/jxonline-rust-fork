# AGENTS.md

## Language

- Write tickets (title, description, notes) in Vietnamese.
- Write pull requests (title and description) in Vietnamese.

## Reference source

- **Single RE reference (`jx_linux_y`, 6.0 Bạch Kim):**
  - `re/dump/jx_linux_y`: unstripped, unpacked 32-bit Linux server binary (`ELF 32-bit`, `31 MB`) with full DWARF `debug_info`. Use REA MCP + Ghidra 12.2 (`open_binary`, `procedure_pseudo_code`) to decompile and verify original server behavior directly before writing or changing gameplay logic.
  - `re/dump/core_functions.txt`: full list of 8,054 original C++ functions (`addr\tsize\tmangled_name`).
  - `re/dump/lua_functions.txt`: full list of 1,244 Lua API functions extracted from `TLua_Funcs` (`addr\tlua_name\tmangled_name`).
  - `re/dump/src/`: decompiled C pseudocode from `jx_linux_y`.
  - `RE.md`: shared reverse-engineering notes (key C++ functions and Rust coverage, RE'd features such as PK rules, poison stacking, `KMissle`/`KSkills`, and Lua API progress). Update `RE.md` whenever you RE a new feature.
- Game behavior must follow the original logic in `re/dump/jx_linux_y`. Verify before writing or changing a behavior — do not guess.

## Scope (SHXT — Sơn Hà Xã Tắc)

- Target era is **SHXT (Sơn Hà Xã Tắc)**: cap gameplay features at **skill level 9x** and **đồ Hoàng Kim Môn Phái (HKMP)**.
- Although `re/dump/jx_linux_y` is **6.0 Bạch Kim**, use it only as the reference for **core logic** (combat, damage, PK, `KMissle`/`KSkill` up to 9x, poison, EXP/drop, items/HKMP, shop, trade, team, tasks).
- **Do not** implement or leak later-era / "siêu nhân" systems found in 6.0 or newer builds, including:
  - Skill **120 / 150+** and later-era skills/passives.
  - **Đồ Bạch Kim** (Platinum equipment) and later-era upgrade/enchanting systems.
  - **Bạn đồng hành** / partner (`KPartnerSetting`, `KFightPartner`).
  - **Chuyển sinh / trùng sinh**, **kinh mạch**, **chân nguyên**, **ấn**, **phi phong**, **mặt nạ / trang sức đời sau**, or other post-SHXT stat bloat.
  - Later-era cross-server / league features (`NW_*`, etc.) unless explicitly requested by the user.
- If a feature in `jx_linux_y` mixes core SHXT logic with post-SHXT hooks, keep only the SHXT behavior and strip the later-era parts. When unsure whether a feature belongs to SHXT, stop and ask the user.

## Lua scripts & data priority

- **Prioritize Lua scripts and data from the SHXT 2006 client** (`data/client/` / original SHXT 2006 client assets).
- **Only** use data or scripts from the server folder (e.g. `~/jxser_6_bachkim/server1/` or other server dumps) when the required data cannot be obtained from the SHXT 2006 client.
- **Explicit notification required:** Whenever you read, copy, or rely on any script or file from a server folder instead of the SHXT 2006 client, you **must clearly inform the user** (naming the exact file and explaining why it could not be taken from the client).
- Do not hardcode Lua script logic into Rust code; evaluate Lua scripts through the VM instead.

## Issue workflow

1. Always switch to `main` and pull the latest changes from the repo first (`git checkout main && git pull origin main`), then create a new branch from `main` for each issue.
2. Implement the fix/feature using `re/dump/jx_linux_y` (6.0 Bạch Kim) as the single RE reference. Update `RE.md` with newly RE'd functions/addresses.
3. Commit, push the branch, create a PR in Vietnamese via `gh pr create`, and tick completed checkboxes in the GitHub issue via `gh issue edit`.

## Runtime data

- Do not commit runtime data such as `data/client/skill_binds/` (already in `.gitignore`).
