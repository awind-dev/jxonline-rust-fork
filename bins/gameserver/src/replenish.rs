//! Timed life recovery (`lifereplenish_v`) that a healing missile gives to its caster.
//!
//! - `KMissle::ProcessCollision` (`0x0808c950`): with `DmgInterval`, the missile acts again only when
//!   the game time is **after** the last action + `DmgInterval`.
//! - `KNpc::SetStateSkillEffect` (`0x080a11b0`): the same skill resets the time and does not stack.
//! - `KNpc::ProcessState` (`0x0809f6f0`): adds `m_CurrentLifeReplenish` every 10 frames, before it
//!   counts the state time down, so a state of `n` frames takes part in `n + 1` checks.

use crate::player::SkillDef;

/// Map cell of 32 px: the missile stands on it, and acts only on a caster who is still there.
pub(crate) type Cell = (i32, i32, i32);

pub(crate) fn cell_of(world: i32, x: i32, y: i32) -> Cell {
    (world, x.div_euclid(32), y.div_euclid(32))
}

#[derive(Clone, Debug)]
struct HealMissile {
    skill_id: u16,
    level: i32,
    amount: i32,
    frames: u64,
    cell: Cell,
    /// Frames at which the missile acts, in order.
    hits: Vec<u64>,
}

#[derive(Clone, Debug)]
struct HealState {
    skill_id: u16,
    level: i32,
    amount: i32,
    last_frame: u64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct LifeReplenish {
    missiles: Vec<HealMissile>,
    states: Vec<HealState>,
}

/// Frames after the cast at which a standing missile of `def` acts on a target that stays on it.
fn hit_frames(def: &SkillDef) -> Vec<u64> {
    let start = def.wait_time.max(0) as u64;
    let life = def.missle_life_time.max(1) as u64;
    if def.missle_dmg_interval == 0 {
        return vec![start];
    }
    (0..life)
        .step_by(def.missle_dmg_interval as usize + 1)
        .map(|f| start + f)
        .collect()
}

impl LifeReplenish {
    /// `value` is `lifereplenish_v` of the skill at `level`: (life each 10 frames, state frames, -).
    pub fn cast(&mut self, skill_id: u16, level: i32, def: &SkillDef, value: (i32, i32, i32), now: u64, cell: Cell) {
        let (amount, frames, _) = value;
        if amount <= 0 || frames <= 0 {
            return;
        }
        self.missiles.push(HealMissile {
            skill_id,
            level,
            amount,
            frames: frames as u64,
            cell,
            hits: hit_frames(def).into_iter().map(|f| now + f).collect(),
        });
    }

    /// Runs one frame. Returns the life to add on this frame.
    pub fn tick(&mut self, now: u64, cell: Cell) -> i32 {
        self.states.retain(|s| s.last_frame >= now);
        let life = if now % 10 == 0 { self.states.iter().map(|s| s.amount).sum() } else { 0 };
        let mut missiles = std::mem::take(&mut self.missiles);
        for m in &mut missiles {
            let due = m.hits.iter().take_while(|h| **h <= now).count();
            if due > 0 {
                m.hits.drain(..due);
                if m.cell == cell {
                    self.set_state(m, now);
                }
            }
        }
        missiles.retain(|m| !m.hits.is_empty());
        self.missiles = missiles;
        life
    }

    fn set_state(&mut self, m: &HealMissile, now: u64) {
        let last_frame = now + m.frames + 1;
        match self.states.iter_mut().find(|s| s.skill_id == m.skill_id) {
            Some(s) if s.level > m.level => {}
            Some(s) => *s = HealState { skill_id: m.skill_id, level: m.level, amount: m.amount, last_frame },
            None => self.states.push(HealState {
                skill_id: m.skill_id,
                level: m.level,
                amount: m.amount,
                last_frame,
            }),
        }
    }

    pub fn clear(&mut self) {
        self.missiles.clear();
        self.states.clear();
    }
}
