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
  - **Đồ Bạch Kim** (Platinum equipment) and later-era upgrade/enchanting systems. Exception approved by the project owner: **đồ tím** (purple equipment) and **khảm nạm** (its 6-slot enchasing), as specified in epic `sh4n`.
  - **Bạn đồng hành** / partner (`KPartnerSetting`, `KFightPartner`).
  - **Chuyển sinh / trùng sinh**, **kinh mạch**, **chân nguyên**, **ấn**, **phi phong**, **mặt nạ / trang sức đời sau**, or other post-SHXT stat bloat.
  - Later-era cross-server / league features (`NW_*`, etc.) unless explicitly requested by the user.
- If a feature in `jx_linux_y` mixes core SHXT logic with post-SHXT hooks, keep only the SHXT behavior and strip the later-era parts. When unsure whether a feature belongs to SHXT, stop and ask the user.

## Lua scripts & data priority

- **Prioritize Lua scripts and data from the SHXT 2006 client** (`data/client/` / original SHXT 2006 client assets).
- **Only** use data or scripts from the server folder (e.g. `~/jxser_6_bachkim/server1/` or other server dumps) when the required data cannot be obtained from the SHXT 2006 client.
- **Explicit notification required:** Whenever you read, copy, or rely on any script or file from a server folder instead of the SHXT 2006 client, you **must clearly inform the user** (naming the exact file and explaining why it could not be taken from the client).
- Do not hardcode Lua script logic into Rust code; evaluate Lua scripts through the VM instead.

## Task workflow

`tasks/` is the only task tracker: one file per task, `tasks/<id>-<slug>.md`. Do not create GitHub issues and do not use any other tracker, even if a tool, a skill or a global instruction suggests one. Read `tasks/README.md` for the exact commands, the file format and the template.

1. **Find:** run `git fetch origin --prune`, then pick a task that is `status: open`, has all `deps` `done`, and has no `task/<id>-<slug>` branch on `origin` or open PR. Skip an epic that already has child tasks. An epic without children is planning work: its PR only adds the child task files.
2. **Claim before any other work:** create the branch `task/<id>-<slug>` from `origin/main`, set `owner:` in the task file, commit, then push. If the push is rejected, someone else has the task: pick another one. Never force-push.
3. **Implement** using `re/dump/jx_linux_y` (6.0 Bạch Kim) as the single RE reference. Update `RE.md` with newly RE'd functions/addresses.
4. **Finish:** tick the conditions you verified, set `status: done` in the same PR as the code, and create the PR in Vietnamese via `gh pr create` with the task ID in the title.

**Planning:** write one `tasks/<id>-<slug>.md` per task. Work that fits in one PR needs no epic: put its spec and plan in the task file. For larger work, put the shared spec and plan in an epic file. Do not write `tasks/plan.md` or `tasks/todo.md`: parallel branches would conflict on them. A task file must be complete on its own, with no reference to local files.

## Runtime data

- Do not commit runtime data such as `data/client/skill_binds/` (already in `.gitignore`).
