---
status: done
type: task
priority: 3
parent:
deps: []
owner: huynq55-v3
---

# [Gameserver] Tách `listen.rs` (10.346 dòng) thành module directory

## Bối cảnh

`bins/gameserver/src/listen.rs` hiện dài **10.346 dòng** (72 hàm), gộp chung struct `Role`/`World`, nạp world/safe zone, tick đạn/chiêu thức, phần thưởng khi NPC chết, vòng lặp TCP `serve`/`client`, toàn bộ command handler và 1.395 dòng `#[cfg(test)]`. Điều này khiến mọi PR đụng tới `gameserver` dễ xung đột và khó review.

PR #146 và #147 đã tách thành công `lua_vm.rs` (6.000 dòng) thành `lua_vm/{mod,eval,tests,api/*}.rs` theo cách tách cơ học, không đổi logic.

## Việc cần làm

Tách **cơ học, không đổi bất kỳ hành vi/logic nào** `bins/gameserver/src/listen.rs` thành module directory `bins/gameserver/src/listen/`:

| File | Nội dung (dòng hiện tại tham chiếu) |
|---|---|
| `listen/mod.rs` | `Role`, `Account`, `World`, `SaveJob`, `MapObjInstance`, `serve`, `client`, `disconnect_session`, các helper push/save/session (`L1..L1628`, `L3113..L3228`) |
| `listen/combat_tick.rs` | `PendingProjectile`, `ActiveMissile`, `PendingMissleEvent`, `apply_npc_death_rewards`, `distribute_npc_death_exp`, `compute_npc_hit_damage`, `tick_projectiles`, `spawn_skill_missiles`, `spawn_ring_missiles`, `tick_missiles` (`L829..L894`, `L1629..L3112`) |
| `listen/world_data.rs` | `build_map_objs`, `load_revive_positions`, `index_trap_scripts`, `build_safe_zones`, `sync_zone_fight_state`, `sync_world_transition_fight_state`, `spawn_ladder_updates` (`L680..L770`, `L895..L1208`) |
| `listen/commands.rs` | `clean_line`, `escape_dlg_text`, `grant_town_portals`, `try_use_town_portal`, `flush_pending`, `emit_store_box_lines`, `command(...)` (`L3229..L8950`) |
| `listen/tests.rs` | Toàn bộ `#[cfg(test)] mod tests` (`L8951..L10346`) |

Có thể chia thành 2 PR nhỏ để dễ review (PR 1: tách `tests.rs` + `world_data.rs` + `combat_tick.rs`; PR 2: tách `commands.rs`).

## Hoàn thành khi

- [x] `bins/gameserver/src/listen.rs` được thay bằng `bins/gameserver/src/listen/` theo các module trên (hoặc tương đương hợp lý).
- [x] `cargo test -p gameserver` pass toàn bộ, không phát sinh warning mới.
- [x] Không thay đổi hành vi/logic game.

## Ngoài phạm vi

- Không refactor logic gameplay hay đổi giao thức.
- Không dọn warning cũ của các module khác.
