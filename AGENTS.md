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

GitHub Issues in `huynq55-v3/jxonline-rust` is the only task tracker. Do not use any other tracker and do not write plan or todo files in the repo, even if a tool, a skill or a global instruction suggests it. People follow the work on the [project board](https://github.com/users/hukadev/projects/2); agents use the commands below. They need a recent `gh`.

The user usually gives an issue URL ("implement this issue") or says "implement open tasks". Do all the steps yourself: the user does not have to know them.

1. **Find.** An issue is ready when it is open, has no assignee, has no `blocked` label, waits for no open issue, and is not an epic that already has sub-issues. A priority label (`P1` first, `P4` last, unlabeled after `P4`) is optional for claiming. List the ready issues, best first:

   ```bash
   gh issue list -R huynq55-v3/jxonline-rust --state open --limit 200 \
     --search 'no:assignee -is:blocked -label:blocked sort:created-asc' \
     --json number,title,labels,subIssuesSummary \
     --jq '[.[] | select(.subIssuesSummary.total == 0)] | sort_by(([.labels[].name | select(test("^P[1-4]$"))][0]) // "P9") | .[] | "#\(.number) \([.labels[].name] | join(",")) \(.title)"'
   ```

   - With an issue URL, take that issue. If it is not ready, tell the user why, and propose a ready issue: first from the same epic, then from the top of the list. If the issue is already assigned to the user, continue it.
   - With "open tasks", take the first issue of the list.
   - Read the issue, its comments and its parent epic: the epic holds the shared design and rules.
2. **Claim before any other work.** Comment `/claim`, then wait up to 2 minutes until the assignee is the user's account. Trust the assignee, not the reply. If someone else has the issue, pick another one. If there is still no assignee after 2 minutes, read the comments: the oldest `/claim` without a later `/unclaim` or a refusal from the bot has the issue. If it is yours, start, and tell the user that the Action did not run.

   ```bash
   gh issue comment <N> -R huynq55-v3/jxonline-rust --body '/claim'
   gh issue view <N> -R huynq55-v3/jxonline-rust --json assignees --jq '.assignees[].login'
   ```
3. **Implement** on a new branch from the newest `main`, using `re/dump/jx_linux_y` (6.0 Bạch Kim) as the single RE reference. Update `RE.md` with newly RE'd functions/addresses. Without write access, push the branch to a fork. Never force-push.
4. **Test.** Run `cargo test --workspace`. CI has no `data/`, so it ignores about half of the tests: run them on a computer with `data/` when you change game rules. A new test that needs `data/` gets one more line under `#[test]`, or CI fails:

   ```rust
   #[cfg_attr(no_server_data, ignore = "cần data/server")] // or: no_client_data, "cần data/client"
   ```

   - **Headless scenario harness (PvE & PvP/PK):** For gameplay rules that would otherwise require manual in-game testing (skills, weapon gates, safe zones, missile layouts, `IsUseAR`, level scaling, PK modes, PvP damage/death), add a scenario test in `bins/gameserver/src/listen/tests/scenario.rs` using `ScenarioWorld`, `PlayerCfg`, `DummyCfg`, `exec`, `tick`, and `ScenarioReport` (see `README.md`). Run it with `--nocapture` and paste the resulting Markdown table as proof in the PR. Reserve manual in-game checks for client rendering/VFX/UI.
5. **Finish.** Do and verify every condition under "Hoàn thành khi" in the issue (see "Completion conditions" below). Then open the PR in Vietnamese with `gh pr create`. List every condition in the description with its proof, for example the command and its result. For UI tasks, post before/after in-game screenshots in the PR when possible. Write `Closes #<N>` only when all conditions are met. If not, write `Refs #<N>` and comment on the issue. The `test` check must be green. It does not run while the PR has merge conflicts: merge `main` first.
6. **Stop.** If the work stops before a PR, first comment on the issue which conditions are not met, then comment `/unclaim`.

**Completion conditions.** These rules apply to every issue, also in a shared PR:

- You must do and verify every condition under "Hoàn thành khi". Do not skip one, and do not change its text to make it pass.
- With write access, tick the box of each condition that you verified in the issue. Without it, the list in the PR is sufficient. Never tick a condition that you did not verify.
- A condition can stay unmet only because of a real blocker: missing data, a missing tool, or a decision or check that only a person can make. "Not tested" and "takes too long" are not blockers.
- For each unmet condition, you must write a comment on the issue in Vietnamese: the condition, the blocker, what you tried, and the next step. A note in the PR or in the chat does not replace this comment. The issue stays open.

**Shared PR.** Sometimes several people work on one large PR, for example #161. A PR is shared when its author or someone with write access says so in the PR, or when the user tells you to work on it. Then these rules replace the steps above:

- Its issue stays with its assignee. Do not `/claim` it, and do not stop because it is taken.
- Read the PR description, its comments and the open PRs into its branch, to see which parts others do. Choose a free part. If the part has its own issue, `/claim` that issue. Then comment on the PR which part you take.
- Start from the newest commit of the PR branch, not from `main`, and take later updates from that branch. Work on your own branch and open a PR with the shared branch as its base: `gh pr create --base <shared branch>`. Push directly to the shared branch only with write access and when its owner allows it. Pull first.
- `Closes #<N>` closes an issue only when a PR merges into `main`. In a PR into the shared branch, write `Refs #<N>`. When that PR merges, add `Closes #<N>` to the description of the shared PR, or ask its author to do it.

If a PR is not shared, do not push to its branch. Pick another issue, or ask its author in a comment.

**Planning.** One task is one issue and fits in one PR. Larger work is an epic: its issue holds the shared design, and its tasks are sub-issues. An epic without sub-issues is planning work: claim it, create one issue per task, comment the list on the epic, then comment `/unclaim`. It needs no PR.

**Create an issue.** Search for a duplicate first. Use the sections of `.github/ISSUE_TEMPLATE/task.md`, in Vietnamese. The text must be complete on its own: no local files, no chat, no personal information. Start the body with the lines `Thuộc epic: #N`, `Phụ thuộc: #A, #B` and `Ưu tiên: 2`. With write access, also set them: `gh issue create --label P2 --parent <N> --blocked-by <A>,<B>`. Without it, someone with write access triages the issue later.

**Triage** (write access, only when the user asks). For each open issue without a `P1`-`P4` label: check the scope, the text and duplicates, then set the priority label, the parent and the blocking issues from the first lines of the body.

**Abandoned work.** If a claimed issue has no PR and no comment for 14 days, tell the user. Do not take it over yourself.

**PR review flow.** Use GitHub's native signals so reviewers and AI agents can immediately pick the right PRs without scanning every thread:

- **Skip** draft PRs and your own PRs unless explicitly asked.
- **First review:** pick open, non-draft PRs with no review yet and green CI (`test`).
- **Fix comments / fix review:** when asked to `"fix comments"`, `"fix review"`, or similar, list your own open PRs that have feedback (`CHANGES_REQUESTED` first), read their reviews and inline comments, apply fixes, run relevant tests, push, re-request review on GitHub (if possible), and post a short reply mentioning `@<reviewer>`:

  ```bash
  gh pr list -R huynq55-v3/jxonline-rust --state open --author @me \
    --json number,title,headRefName,reviewDecision,reviews,comments \
    --jq '.[] | select(.reviewDecision == "CHANGES_REQUESTED" or (.reviews | length > 0) or (.comments | length > 0)) | "#\(.number) [\(.reviewDecision)] \(.headRefName) - \(.title)"'
  ```
- **On approve:** keep detailed review feedback as needed. If the reviewer has merge access, CI is green, and the PR is mergeable, **approve and merge** directly. If an approved PR has merge conflicts, the reviewer's agent may resolve the conflicts (merging `main`, never force-pushing), wait for CI (`test`) to go green, and merge it if it has merge access. After merging a PR, delete its remote branch (e.g. `gh pr merge --delete-branch`). Otherwise (no merge access or intentionally holding merge), approve with a short line like `OK, can merge` and mention `@<author>` (or owner).

## Runtime data

- Do not commit runtime data such as `data/client/skill_binds/` (already in `.gitignore`).
