# AGENTS.md

## Language

- Write tickets (title, description, notes) in Vietnamese.
- Write pull requests (title and description) in Vietnamese.

## Reference source

- **Primary RE reference (`jx_linux_y`, 6.0 Bạch Kim):**
  - `re/dump/jx_linux_y`: unstripped, unpacked 32-bit Linux server binary (`ELF 32-bit`, `31 MB`) with full DWARF `debug_info`. Use REA MCP + Ghidra 12.2 (`open_binary`, `procedure_pseudo_code`) to decompile and verify original server behavior directly before writing or changing gameplay logic.
  - `re/dump/core_functions.txt`: full list of 8,054 original C++ functions (`addr\tsize\tmangled_name`).
  - `re/dump/lua_functions.txt`: full list of 1,244 Lua API functions extracted from `TLua_Funcs` (`addr\tlua_name\tmangled_name`).
  - `RE.md`: shared reverse-engineering notes (key C++ functions and Rust coverage, RE'd features such as PK rules, poison stacking, `KMissle`/`KSkills`, and Lua API progress). Update `RE.md` whenever you RE a new feature.
- **Secondary reference (read-only):** `original-jxonline-minhphung/` is the older JX Online C++ source. Use it for UI layouts, data formats, and cross-checking alongside `re/dump/jx_linux_y`.
  - Many of its files use GBK encoding. Read them with `iconv -f GBK -t UTF-8 -c <file>`.
- Game behavior must follow the original logic. Verify against `re/dump/jx_linux_y` (and `original-jxonline-minhphung/` when relevant) before you write or change a behavior — do not guess.

## Issue workflow

1. Create a new branch from `main` for each issue.
2. Implement the fix/feature, cross-referencing both `original-jxonline-minhphung/` and `re/dump/jx_linux_y` (6.0 Bạch Kim), prioritizing `jx_linux_y` (6.0 Bạch Kim). Update `RE.md` with newly RE'd functions/addresses.
3. Commit, push the branch, create a PR in Vietnamese via `gh pr create`, and tick completed checkboxes in the GitHub issue via `gh issue edit`.

## Runtime data

- Do not commit runtime data such as `data/client/skill_binds/` (already in `.gitignore`).
