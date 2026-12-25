//! Missiles drawn from the server's `mnew` and `mend` lines instead of from `pcast`, so the
//! picture shows where each missile really flies and ends.

use bevy::prelude::*;

use crate::audio::Audio;
use crate::hud_ui::{SkillCatalog, GAME_FPS};
use crate::jx_features::{
    dir_from_screen, position_spr_effect, spawn_impact_burst, AnimInfo, MissleCatalog, MissleDef,
};
use crate::{AnimCache, Files, Form, NpcAction, NpcMark, RemotePlayers};

/// A missile without a `mend` disappears this long after its last flying tick.
const LOST_AFTER_SECS: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EndReason {
    Hit,
    Expire,
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NewMissile {
    pub mid: u32,
    pub skill_id: u16,
    pub start: Vec2,
    /// Scene px per tick.
    pub vel: Vec2,
    pub move_kind: i32,
    /// Ticks before the flight starts, then ticks of flight.
    pub delay: f32,
    pub life: f32,
    /// Id of the NPC to follow (`MOVE_FOLLOW`) or first height speed (`MOVE_PARABOLA`).
    pub arg: i64,
}

/// `eMissleMoveKind` of the original, as in the gameserver.
const MOVE_FOLLOW: i32 = 5;
const MOVE_PARABOLA: i32 = 7;
const MOVE_ROLL_BACK: i32 = 100;

impl NewMissile {
    /// Ticks of flight done `ticks` after the `mnew` line.
    fn flown(&self, ticks: f32) -> f32 {
        (ticks - self.delay).clamp(0.0, self.life)
    }

    /// Flown ticks after which a `MOVE_ROLL_BACK` missile turns round.
    fn turn(&self) -> f32 {
        (self.life / 2.0).floor()
    }

    /// Scene position `ticks` after the `mnew` line, for all kinds but `MOVE_FOLLOW`.
    fn position(&self, ticks: f32) -> Vec2 {
        let mut flown = self.flown(ticks);
        if self.move_kind == MOVE_ROLL_BACK && flown > self.turn() {
            flown = 2.0 * self.turn() - flown;
        }
        self.start + self.vel * flown
    }

    /// Velocity at that time: it turns the sprite.
    fn heading(&self, ticks: f32) -> Vec2 {
        let back = self.move_kind == MOVE_ROLL_BACK && self.flown(ticks) > self.turn();
        if back { -self.vel } else { self.vel }
    }

    /// Frame of a sprite that plays once: its frames share the whole flight, whatever the
    /// interval in `AnimFileInfo2` (54 has 40 frames, interval 3 and 39 ticks).
    fn frame_once(&self, ticks: f32, frames: usize) -> usize {
        let done = self.flown(ticks) / self.life.max(1.0);
        ((done * frames as f32) as usize).min(frames.saturating_sub(1))
    }

    /// Height in px. Mirrors `KMissle::OnFly` (`0x0808d8e0`): integrates `z_acc` (1/1024 px/tick²)
    /// for any `move_kind` when `z_acc != 0` — arcs (`MOVE_PARABOLA`) use `arg` as initial Z speed,
    /// while sky-drops (e.g. `362` M171, `105` M8, `108` M9) use `z_speed` from `missles.txt`.
    fn height(&self, ticks: f32, base: i32, z_speed: i32, z_acc: i32) -> i32 {
        let vz0 = if self.move_kind == MOVE_PARABOLA {
            self.arg as f32
        } else if z_acc != 0 {
            z_speed as f32
        } else {
            return base;
        };
        let n = self.flown(ticks);
        let rise = (vz0 * n - z_acc as f32 * n * (n - 1.0) / 2.0) / 1024.0;
        (base as f32 + rise).max(0.0).round() as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MissileOp {
    New(NewMissile),
    End { mid: u32, at: Vec2, reason: EndReason },
    /// A missile of `skill_id` hit something here and flies on.
    Pierce { skill_id: u16, at: Vec2 },
    /// The player was moved to this map; missiles of another map are dropped.
    Warp(i32),
}

impl MissileOp {
    /// Reads `mnew <mid> <caster> <skill> <lv> <x> <y> <vx> <vy> <move_kind> <delay> <life> <arg>`
    /// or `mend <mid> <x> <y> <hit|expire|gone>` or `mhit <skill> <x> <y> srv`.
    pub(crate) fn parse(parts: &[&str]) -> Option<Self> {
        let num = |i: usize| parts.get(i)?.parse::<f32>().ok().filter(|v| v.is_finite());
        match *parts.first()? {
            "mnew" => Some(Self::New(NewMissile {
                mid: parts.get(1)?.parse().ok()?,
                skill_id: parts.get(3)?.parse().ok()?,
                start: Vec2::new(num(5)?, num(6)?),
                vel: Vec2::new(num(7)?, num(8)?),
                move_kind: parts.get(9)?.parse().ok()?,
                delay: num(10)?.max(0.0),
                life: num(11)?.max(0.0),
                arg: parts.get(12)?.parse().ok()?,
            })),
            "mend" => Some(Self::End {
                mid: parts.get(1)?.parse().ok()?,
                at: Vec2::new(num(2)?, num(3)?),
                reason: match *parts.get(4)? {
                    "hit" => EndReason::Hit,
                    "expire" => EndReason::Expire,
                    "gone" => EndReason::Gone,
                    _ => return None,
                },
            }),
            "mhit" if parts.get(4) == Some(&"srv") => Some(Self::Pierce {
                skill_id: parts.get(1)?.parse().ok()?,
                at: Vec2::new(num(2)?, num(3)?),
            }),
            _ => None,
        }
    }
}

#[derive(Component)]
pub(crate) struct ServerMissile {
    new: NewMissile,
    /// Seconds since the `mnew` line.
    t: f32,
    flying: bool,
    /// Where a `MOVE_FOLLOW` missile is, and its velocity.
    pos: Vec2,
    vel: Vec2,
}

impl ServerMissile {
    /// Flies `ticks` ticks towards `target`, or straight on without one.
    fn follow(&mut self, ticks: f32, target: Option<Vec2>) {
        let speed = self.new.vel.length();
        let mut step = speed * ticks;
        if let Some(to) = target.map(|t| t - self.pos).filter(|d| d.length() > 1.0) {
            self.vel = to.normalize() * speed;
            step = step.min(to.length());
        }
        self.pos += self.vel.normalize_or_zero() * step;
    }
}

/// Applies the queued lines in order, then moves and draws every live missile.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tick_server_missiles(
    mut commands: Commands,
    time: Res<Time>,
    form: Res<Form>,
    files: Res<Files>,
    skills: Res<SkillCatalog>,
    missles: Res<MissleCatalog>,
    audio: Res<Audio>,
    mut remote: ResMut<RemotePlayers>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    mut map: Local<Option<i32>>,
    // By `mid`: the entity and its skill.
    mut live: Local<std::collections::HashMap<u32, (Entity, u16)>>,
    npcs: Query<&NpcMark>,
    mut missiles: Query<(&mut Transform, &mut Sprite, &mut Visibility, &mut ServerMissile)>,
) {
    if !form.in_game {
        // Lines that come with the reply to `enter` wait here until the game starts.
        if map.take().is_some() {
            // The return to the login screen may have removed them already.
            for (_, (e, _)) in live.drain() {
                commands.entity(e).try_despawn();
            }
            remote.missile_ops.clear();
        }
        return;
    }
    if map.is_none() {
        *map = form.spawn.map(|s| s.0);
    }

    // Many missiles can start or hit in one frame (a trap blast has 16): one sound is enough.
    let mut sounds = std::collections::BTreeSet::new();
    for op in std::mem::take(&mut remote.missile_ops) {
        match op {
            MissileOp::New(new) => {
                if let Some(def) = missles.for_skill(&skills, new.skill_id) {
                    if !def.start_spr.is_empty() {
                        spawn_impact_burst(
                            &mut commands,
                            &files,
                            &def.start_spr,
                            def.start_info,
                            new.start,
                            def.height,
                        );
                    }
                    sounds.insert(def.start_snd.as_str());
                }
                let e = commands
                    .spawn((
                        Sprite::default(),
                        bevy::sprite::Anchor::TOP_LEFT,
                        Transform::default(),
                        Visibility::Hidden,
                        ServerMissile { new, t: 0.0, flying: false, pos: new.start, vel: new.vel },
                    ))
                    .id();
                if let Some((old, _)) = live.insert(new.mid, (e, new.skill_id)) {
                    commands.entity(old).despawn();
                }
            }
            MissileOp::End { mid, at, reason } => {
                let Some((e, skill_id)) = live.remove(&mid) else { continue };
                let end_state = missiles.get(e).ok().map(|(_, _, _, m)| (m.new, m.t));
                commands.entity(e).despawn();
                let Some(def) = missles.for_skill(&skills, skill_id) else { continue };
                let end_height = end_state
                    .map(|(nm, t)| nm.height(t * GAME_FPS, def.height, def.z_speed, def.z_acc))
                    .unwrap_or(def.height);
                let effect = match reason {
                    EndReason::Gone => None,
                    EndReason::Hit => collide_effect(def).or_else(|| vanish_effect(def)),
                    EndReason::Expire => vanish_effect(def),
                };
                if let Some((spr, info, snd)) = effect {
                    spawn_impact_burst(&mut commands, &files, spr, info, at, end_height);
                    sounds.insert(snd);
                }
            }
            MissileOp::Pierce { skill_id, at } => {
                let Some(def) = missles.for_skill(&skills, skill_id) else { continue };
                if let Some((spr, info, _)) = collide_effect(def) {
                    spawn_impact_burst(&mut commands, &files, spr, info, at, def.height);
                }
                sounds.insert(&def.collide_snd);
            }
            MissileOp::Warp(to) => {
                if map.replace(to) != Some(to) {
                    for (_, (e, _)) in live.drain() {
                        commands.entity(e).despawn();
                    }
                }
            }
        }
    }

    let dt = time.delta_secs();
    live.retain(|_, (e, _)| {
        // An entity spawned in this frame is drawn from the next frame on.
        let Ok((mut tf, mut sp, mut vis, mut m)) = missiles.get_mut(*e) else { return true };
        m.t += dt;
        let ticks = m.t * GAME_FPS;
        let flown = ticks - m.new.delay;
        if flown < 0.0 {
            return true;
        }
        if flown > m.new.life + LOST_AFTER_SECS * GAME_FPS {
            commands.entity(*e).despawn();
            return false;
        }
        if flown >= m.new.life {
            // Stop drawing once local flight time ends so a late `mend` never freezes the sprite
            // at the edge of its range; keep the entity briefly in case `mend` plays a burst.
            *vis = Visibility::Hidden;
            return true;
        }
        let (mut at, mut heading) = (m.new.position(ticks), m.new.heading(ticks));
        if m.new.move_kind == MOVE_FOLLOW {
            let step = m.new.flown(ticks) - m.new.flown(ticks - dt * GAME_FPS);
            let id = m.new.arg;
            let target = npcs
                .iter()
                .find(|n| id != 0 && n.id as i64 == id && n.action != NpcAction::Dead)
                .map(|n| n.render_pos);
            m.follow(step, target);
            (at, heading) = (m.pos, m.vel);
        }
        let Some(def) = missles.for_skill(&skills, m.new.skill_id) else { return true };
        if !m.flying {
            m.flying = true;
            sounds.insert(def.fly_snd.as_str());
        }
        let Some(spr) = files.spr(&def.fly_spr) else { return true };
        let dirs = (spr.directions as usize).max(1);
        let per_dir = (spr.frames.len() / dirs).max(1);
        let frame = if def.loop_play {
            (flown / def.fly_info.interval.max(1) as f32) as usize % per_dir
        } else {
            m.new.frame_once(ticks, per_dir)
        };
        let dir = dir_from_screen(heading.x, heading.y * 0.5, dirs);
        position_spr_effect(
            &files,
            &mut cache,
            &mut images,
            &def.fly_spr,
            dir * per_dir + frame,
            at,
            m.new.height(ticks, def.height, def.z_speed, def.z_acc),
            0.05,
            &mut tf,
            &mut sp,
            &mut vis,
        );
        true
    });
    for snd in sounds {
        audio.play_skill_sfx(snd);
    }
}

type Effect<'a> = (&'a str, AnimInfo, &'a str);

fn collide_effect(def: &MissleDef) -> Option<Effect<'_>> {
    (!def.collide_spr.is_empty())
        .then_some((def.collide_spr.as_str(), def.collide_info, def.collide_snd.as_str()))
}

/// A blast such as 352 names its own sprite here without frame data: that is no effect.
fn vanish_effect(def: &MissleDef) -> Option<Effect<'_>> {
    (!def.vanish_spr.is_empty() && def.vanish_info.total_frames > 0)
        .then_some((def.vanish_spr.as_str(), def.vanish_info, def.vanish_snd.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Option<MissileOp> {
        MissileOp::parse(&line.split_whitespace().collect::<Vec<_>>())
    }

    #[test]
    fn reads_mnew_and_mend_afwf() {
        let Some(MissileOp::New(m)) = parse("mnew 7 99 339 11 600 1040 29.50 -3.25 1 5 16 0") else {
            panic!("mnew");
        };
        assert_eq!((m.mid, m.skill_id, m.move_kind), (7, 339, 1));
        assert_eq!((m.start, m.vel), (Vec2::new(600.0, 1040.0), Vec2::new(29.5, -3.25)));
        assert_eq!((m.delay, m.life), (5.0, 16.0));
        for (word, reason) in
            [("hit", EndReason::Hit), ("expire", EndReason::Expire), ("gone", EndReason::Gone)]
        {
            let want = MissileOp::End { mid: 7, at: Vec2::new(10.0, 20.0), reason };
            assert_eq!(parse(&format!("mend 7 10 20 {word}")), Some(want));
        }
        let pierce = MissileOp::Pierce { skill_id: 339, at: Vec2::new(10.0, 20.0) };
        assert_eq!(parse("mhit 339 10 20 srv"), Some(pierce));
        assert_eq!(parse("mhit 141 10 20"), None, "other skills keep the old path");
        for bad in ["mnew 7 99 339", "mnew 7 99 339 11 600 1040 NaN 0 1 5 16 0", "mend 7 10 20 what"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_straight_missile_moves_by_time_and_stops_at_its_life_afwf() {
        let Some(MissileOp::New(m)) = parse("mnew 7 99 339 11 600 1040 30 0 1 5 16 0") else {
            panic!("mnew");
        };
        assert_eq!(m.position(0.0), Vec2::new(600.0, 1040.0));
        assert_eq!(m.position(5.0), Vec2::new(600.0, 1040.0));
        assert_eq!(m.position(13.0), Vec2::new(840.0, 1040.0));
        assert_eq!(m.position(21.0), Vec2::new(1080.0, 1040.0));
        assert_eq!(m.position(40.0), Vec2::new(1080.0, 1040.0));
    }

    fn new(line: &str) -> NewMissile {
        let Some(MissileOp::New(m)) = parse(line) else { panic!("{line}") };
        m
    }

    #[test]
    fn a_rollback_missile_turns_halfway_and_comes_back_e93c() {
        let m = new("mnew 7 99 342 20 600 1040 32 0 100 5 32 0");
        assert_eq!(m.position(5.0), Vec2::new(600.0, 1040.0));
        assert_eq!(m.position(21.0), Vec2::new(600.0 + 16.0 * 32.0, 1040.0));
        assert_eq!(m.position(29.0), Vec2::new(600.0 + 8.0 * 32.0, 1040.0));
        assert_eq!(m.position(37.0), Vec2::new(600.0, 1040.0));
        assert_eq!((m.heading(20.0).x, m.heading(22.0).x), (32.0, -32.0));
    }

    #[test]
    fn an_arc_starts_low_peaks_halfway_and_lands_at_the_target_e93c() {
        // 400 px at speed 16 is 25 ticks: (25 - 1) * 5120 / 2.
        let m = new("mnew 7 99 45 20 600 1040 16 0 7 0 60 61440");
        assert_eq!(m.height(0.0, 10, 10240, 5120), 10);
        let peak = m.height(12.5, 10, 10240, 5120);
        assert!(peak > 300 && peak > m.height(6.0, 10, 10240, 5120) && peak > m.height(19.0, 10, 10240, 5120));
        assert_eq!(m.height(25.0, 10, 10240, 5120), 10);
        assert_eq!(m.position(25.0), Vec2::new(1000.0, 1040.0));
        assert_eq!(m.height(30.0, 10, 10240, 5120), 0, "never below the ground");
    }

    #[test]
    fn a_sky_drop_falls_to_the_ground_using_z_speed_and_z_acc() {
        // Thiên Ngoại Lưu Tinh (362, M171): MoveKind=0, Height=320, Zspeed=-40960, Zacc=1024, LifeTime=14.
        let m = new("mnew 9 99 362 20 600 1040 0 0 0 0 14 0");
        assert_eq!(m.height(0.0, 320, -40960, 1024), 320);
        let mid = m.height(4.0, 320, -40960, 1024);
        assert!(mid > 100 && mid < 200, "mid-fall height should be ~154, got {mid}");
        assert_eq!(m.height(8.0, 320, -40960, 1024), 0, "hits the ground before end of life");
        assert_eq!(m.height(14.0, 320, -40960, 1024), 0, "stays on ground at explode");
    }

    #[test]
    fn a_homing_missile_follows_its_target_e93c() {
        let new = new("mnew 7 99 58 20 0 0 16 0 5 0 36 3");
        let mut m = ServerMissile { new, t: 0.0, flying: true, pos: new.start, vel: new.vel };
        m.follow(2.0, Some(Vec2::new(0.0, 100.0)));
        assert_eq!(m.pos, Vec2::new(0.0, 32.0));
        m.follow(100.0, Some(Vec2::new(0.0, 100.0)));
        assert_eq!(m.pos, Vec2::new(0.0, 100.0), "does not fly past it");
        m.follow(1.0, None);
        assert_eq!(m.pos, Vec2::new(0.0, 116.0), "straight on without a target");
    }

    #[test]
    fn a_sprite_that_plays_once_uses_the_whole_flight_r5mj() {
        let m = new("mnew 7 99 54 20 600 1040 0 0 0 5 39 0");
        assert_eq!(m.frame_once(5.0, 40), 0);
        assert_eq!(m.frame_once(24.5, 40), 20);
        assert_eq!(m.frame_once(60.0, 40), 39);
    }

    #[test]
    fn reads_cuiyan_linear_and_stationary_mnew_ue7r() {
        let m336 = new("mnew 11 99 336 20 600 1040 32.00 0.00 1 10 24 0");
        assert_eq!(m336.skill_id, 336);
        assert_eq!(m336.position(10.0), Vec2::new(600.0, 1040.0));
        assert_eq!(m336.position(15.0), Vec2::new(760.0, 1040.0));
        let m338 = new("mnew 12 99 338 11 700 1040 0.00 0.00 0 2 15 0");
        assert_eq!(m338.skill_id, 338);
        assert_eq!(m338.position(20.0), Vec2::new(700.0, 1040.0));
        assert_eq!(
            parse("mend 11 760 1040 hit"),
            Some(MissileOp::End { mid: 11, at: Vec2::new(760.0, 1040.0), reason: EndReason::Hit })
        );
    }
}
