use crate::{game::Player, mesh::v};
use raylib_sys::Vector3;
use std::f32::consts::PI;

pub const SKILL_DURATION: f32 = 0.94;
pub const SKILL_RELEASE: f32 = 0.30;
pub const SKILL_EMIT: f32 = 0.41;

#[derive(Clone, Copy)]
pub struct Limb {
    pub root: Vector3,
    pub joint: Vector3,
    pub end: Vector3,
}

pub struct Pose {
    pub body_y: f32,
    pub body_pitch: f32,
    pub body_twist: f32,
    pub legs: [Limb; 2],
    pub arms: [Limb; 2],
    pub ring: Vector3,
    pub robe_swing: f32,
}

fn add(a: Vector3, b: Vector3) -> Vector3 {
    v(a.x + b.x, a.y + b.y, a.z + b.z)
}
fn sub(a: Vector3, b: Vector3) -> Vector3 {
    v(a.x - b.x, a.y - b.y, a.z - b.z)
}
fn mul(a: Vector3, n: f32) -> Vector3 {
    v(a.x * n, a.y * n, a.z * n)
}
fn length(a: Vector3) -> f32 {
    (a.x * a.x + a.y * a.y + a.z * a.z).sqrt()
}
fn normalized(a: Vector3) -> Vector3 {
    mul(a, 1.0 / length(a).max(0.0001))
}
fn dot(a: Vector3, b: Vector3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
fn blend(a: Vector3, b: Vector3, t: f32) -> Vector3 {
    add(mul(a, 1.0 - t), mul(b, t))
}
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn chain(root: Vector3, end: Vector3, pole: Vector3, a: f32, b: f32) -> Limb {
    let delta = sub(end, root);
    let distance = length(delta).clamp(0.001, a + b - 0.001);
    let direction = normalized(delta);
    let pole = normalized(sub(pole, mul(direction, dot(pole, direction))));
    let along = (a * a - b * b + distance * distance) / (2.0 * distance);
    let height = (a * a - along * along).max(0.0).sqrt();
    Limb {
        root,
        joint: add(add(root, mul(direction, along)), mul(pole, height)),
        end,
    }
}

pub fn sample(player: &Player, time: f32) -> Pose {
    let strength = player.stride;
    let activity = smooth(player.stride * 5.0);
    let phase = player.gait;
    let skill = player.skill_time;
    let wind = skill.map_or(0.0, |t| smooth(t / SKILL_RELEASE));
    let push = skill.map_or(0.0, |t| smooth((t - SKILL_RELEASE) / 0.13));
    let recover = skill.map_or(0.0, |t| smooth((t - 0.48) / 0.46));
    let casting = if skill.is_some() {
        wind * (1.0 - recover)
    } else {
        0.0
    };
    let body_y =
        0.017 * (phase * 2.0).cos() * strength + (time * 1.8).sin() * 0.008 - casting * 0.045;
    let body_pitch = strength * 0.045 + casting * push * 0.17;
    let body_twist = phase.sin() * strength * 0.07 + casting * (0.12 - 0.22 * push);
    let mut legs = [Limb {
        root: v(0.0, 0.0, 0.0),
        joint: v(0.0, 0.0, 0.0),
        end: v(0.0, 0.0, 0.0),
    }; 2];
    let mut arms = legs;
    for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
        let cycle = phase + index as f32 * PI;
        let phase = cycle.rem_euclid(2.0 * PI);
        let half = if phase < PI {
            phase / PI
        } else {
            (phase - PI) / PI
        };
        let amplitude = (0.20 + 0.25 * strength) * activity;
        let step = if phase < PI {
            -amplitude + 2.0 * amplitude * smooth(half)
        } else {
            amplitude - 2.0 * amplitude * half
        };
        let lift = if phase < PI {
            (half * PI).sin().max(0.0).powf(0.8) * (0.08 + 0.09 * strength) * activity
        } else {
            0.0
        };
        let hip = v(side * 0.135, 0.97 + body_y, 0.0);
        let walking = v(side * 0.15, 0.13 + lift, step);
        let planted = v(side * 0.21, 0.13, if side > 0.0 { 0.22 } else { -0.15 });
        let foot = blend(walking, planted, casting * 0.90);
        legs[index] = chain(hip, foot, v(0.0, 0.0, 1.0), 0.49, 0.49);

        let shoulder = v(side * 0.30, 1.49 + body_y, -side * body_twist * 0.19);
        let idle = if side > 0.0 {
            v(0.43, 1.10, 0.34)
        } else {
            v(-0.34, 0.96, 0.08)
        };
        let walking = add(
            idle,
            v(
                side * 0.025 * strength,
                cycle.sin().abs() * 0.045 * strength,
                -step * 0.68,
            ),
        );
        let gather = v(side * 0.14, 1.33 + body_y, 0.26);
        let release = v(side * 0.25, 1.40 + body_y, 0.69);
        let target = blend(gather, release, push);
        let wrist = blend(walking, blend(idle, target, wind), casting);
        let pole = v(side * 0.75, -0.28, -0.1);
        arms[index] = chain(shoulder, wrist, pole, 0.33, 0.34);
    }
    let hand = arms[1].end;
    let ring = add(hand, v(0.02, 0.15 + (time * 2.0).sin() * 0.018, 0.07));
    Pose {
        body_y,
        body_pitch,
        body_twist,
        legs,
        arms,
        ring,
        robe_swing: phase.sin() * strength * 0.09 + casting * push * 0.07,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feet_plant_and_knees_bend_through_a_full_cycle() {
        let mut player = Player::default();
        player.stride = 1.0;
        let mut lifted = false;
        for frame in 0..120 {
            player.gait = frame as f32 / 120.0 * 2.0 * PI;
            let pose = sample(&player, 0.0);
            for leg in pose.legs {
                assert!(leg.end.y >= 0.129);
                assert!((length(sub(leg.joint, leg.root)) - 0.49).abs() < 0.015);
                assert!((length(sub(leg.end, leg.joint)) - 0.49).abs() < 0.015);
                lifted |= leg.end.y > 0.23;
            }
        }
        assert!(lifted);
    }

    #[test]
    fn skill_moves_palms_from_gather_to_release() {
        let mut player = Player::default();
        player.skill_time = Some(0.25);
        let gather = sample(&player, 0.0);
        player.skill_time = Some(0.45);
        let release = sample(&player, 0.0);
        assert!(release.arms[0].end.z > gather.arms[0].end.z + 0.25);
        assert!(release.arms[1].end.z > gather.arms[1].end.z + 0.25);
    }
    #[test]
    fn planted_foot_cancels_forward_root_motion() {
        let mut player = Player::default();
        player.stride = 1.0;
        player.gait = PI + 0.35;
        let first = sample(&player, 0.0).legs[0].end;
        player.gait = PI + 0.70;
        let second = sample(&player, 0.0).legs[0].end;
        let root_distance = 0.35 * 0.90 / PI;
        assert!((first.z - (second.z + root_distance)).abs() < 0.001);
        assert!((first.y - 0.13).abs() < 0.001 && (second.y - 0.13).abs() < 0.001);
    }
}
