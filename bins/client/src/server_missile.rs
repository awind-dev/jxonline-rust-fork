//! Missiles drawn from the server's `mnew` and `mend` lines instead of from `pcast`, so the
//! picture shows where each missile really flies and ends.

use bevy::prelude::*;

use crate::audio::Audio;
use crate::hud_ui::{SkillCatalog, GAME_FPS};
use crate::jx_features::{
    dir_from_screen, position_spr_effect, spawn_impact_burst, AnimInfo, MissleCatalog, MissleDef,
};
use crate::{AnimCache, Files, Form, RemotePlayers};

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
}

impl NewMissile {
    /// Scene position `ticks` after the `mnew` line.
    fn position(&self, ticks: f32) -> Vec2 {
        self.start + self.vel * (ticks - self.delay).clamp(0.0, self.life)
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
    /// Reads `mnew <mid> <caster> <skill> <lv> <x> <y> <vx> <vy> <move_kind> <delay> <life>`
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
    mut missiles: Query<(&mut Transform, &mut Sprite, &mut Visibility, &mut ServerMissile)>,
) {
    if !form.in_game {
        // Lines that come with the reply to `enter` wait here until the game starts.
        if map.take().is_some() {
            for (_, (e, _)) in live.drain() {
                commands.entity(e).despawn();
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
                        ServerMissile { new, t: 0.0, flying: false },
                    ))
                    .id();
                if let Some((old, _)) = live.insert(new.mid, (e, new.skill_id)) {
                    commands.entity(old).despawn();
                }
            }
            MissileOp::End { mid, at, reason } => {
                let Some((e, skill_id)) = live.remove(&mid) else { continue };
                commands.entity(e).despawn();
                let Some(def) = missles.for_skill(&skills, skill_id) else { continue };
                let effect = match reason {
                    EndReason::Gone => None,
                    EndReason::Hit => collide_effect(def).or_else(|| vanish_effect(def)),
                    EndReason::Expire => vanish_effect(def),
                };
                if let Some((spr, info, snd)) = effect {
                    spawn_impact_burst(&mut commands, &files, spr, info, at, def.height);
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
        let Some(def) = missles.for_skill(&skills, m.new.skill_id) else { return true };
        if !m.flying {
            m.flying = true;
            sounds.insert(def.fly_snd.as_str());
        }
        let Some(spr) = files.spr(&def.fly_spr) else { return true };
        let dirs = (spr.directions as usize).max(1);
        let per_dir = (spr.frames.len() / dirs).max(1);
        let shown = (flown / def.fly_info.interval.max(1) as f32) as usize;
        let frame = if def.loop_play { shown % per_dir } else { shown.min(per_dir - 1) };
        let dir = dir_from_screen(m.new.vel.x, m.new.vel.y * 0.5, dirs);
        position_spr_effect(
            &files,
            &mut cache,
            &mut images,
            &def.fly_spr,
            dir * per_dir + frame,
            m.new.position(ticks),
            def.height,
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
        let Some(MissileOp::New(m)) = parse("mnew 7 99 339 11 600 1040 29.50 -3.25 1 5 16") else {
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
        for bad in ["mnew 7 99 339", "mnew 7 99 339 11 600 1040 NaN 0 1 5 16", "mend 7 10 20 what"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_straight_missile_moves_by_time_and_stops_at_its_life_afwf() {
        let Some(MissileOp::New(m)) = parse("mnew 7 99 339 11 600 1040 30 0 1 5 16") else {
            panic!("mnew");
        };
        assert_eq!(m.position(0.0), Vec2::new(600.0, 1040.0));
        assert_eq!(m.position(5.0), Vec2::new(600.0, 1040.0));
        assert_eq!(m.position(13.0), Vec2::new(840.0, 1040.0));
        assert_eq!(m.position(21.0), Vec2::new(1080.0, 1040.0));
        assert_eq!(m.position(40.0), Vec2::new(1080.0, 1040.0));
    }
}
