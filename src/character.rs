use crate::{
    game::{Player, Point},
    mesh::{rgb, v, Batch, Builder},
};
use raylib_sys::{self as ffi, Material};
use std::f32::consts::TAU;

pub struct QiHero {
    body: Batch,
    skirt: Batch,
    hair: Batch,
    upper_sleeve: Batch,
    lower_sleeve: Batch,
    hand: Batch,
    thigh: Batch,
    shin: Batch,
    boot: Batch,
    ring: Batch,
    current: Batch,
}

impl QiHero {
    pub fn new() -> Self {
        let mut body = Builder::default();
        let mut skirt = Builder::default();
        let mut hair = Builder::default();
        let mut upper_sleeve = Builder::default();
        let mut lower_sleeve = Builder::default();
        let mut hand = Builder::default();
        let mut thigh = Builder::default();
        let mut shin = Builder::default();
        let mut boot = Builder::default();
        let mut ring = Builder::default();
        let mut current = Builder::default();
        let jade = rgb(0x54776a);
        let deep = rgb(0x263d39);
        let ivory = rgb(0xb4b8a8);
        let gold = rgb(0x9f875b);
        let skin = rgb(0xb4997e);
        let black = rgb(0x20242a);

        body.profile(
            v(0.0, 0.0, 0.0),
            24,
            &[
                (0.92, 0.205, 0.151, deep),
                (1.05, 0.21, 0.153, jade),
                (1.13, 0.20, 0.143, jade),
                (1.24, 0.235, 0.161, jade),
                (1.43, 0.31, 0.175, jade),
                (1.52, 0.29, 0.161, jade),
                (1.60, 0.12, 0.10, ivory),
                (1.64, 0.075, 0.066, skin),
            ],
        );
        // Overlapping collar, a narrow brocade placket, and a bronze belt.
        for side in [-1.0, 1.0] {
            body.quad(
                [
                    v(side * 0.09, 1.61, 0.105),
                    v(side * 0.23, 1.47, 0.18),
                    v(side * 0.035, 1.22, 0.181),
                    v(-side * 0.035, 1.35, 0.181),
                ],
                (0.4, 1.0),
                ivory,
            );
            body.tube(
                v(side * 0.11, 1.58, 0.13),
                v(side * 0.035, 1.27, 0.189),
                (0.008, 0.008),
                6,
                gold,
            );
        }
        body.profile(
            v(0.0, 0.0, 0.0),
            24,
            &[
                (1.045, 0.219, 0.163, deep),
                (1.07, 0.222, 0.168, gold),
                (1.105, 0.218, 0.165, gold),
                (1.13, 0.211, 0.159, deep),
            ],
        );
        body.torus(v(0.0, 1.085, 0.175), 0.041, 0.015, 16, gold);
        body.tube(
            v(0.17, 1.08, 0.16),
            v(0.20, 0.66, 0.19),
            (0.009, 0.005),
            6,
            gold,
        );
        body.torus(v(0.20, 0.78, 0.20), 0.036, 0.014, 16, rgb(0xa6c7ac));
        for i in 0..5 {
            let x = 0.185 + i as f32 * 0.007;
            body.tube(
                v(x, 0.67, 0.19),
                v(x - 0.018, 0.53, 0.22),
                (0.004, 0.001),
                5,
                gold,
            );
        }

        // A normally proportioned head with cheek, jaw, brow, nose and eye geometry.
        body.profile(
            v(0.0, 0.0, 0.018),
            24,
            &[
                (1.62, 0.064, 0.066, skin),
                (1.67, 0.082, 0.085, skin),
                (1.73, 0.112, 0.099, skin),
                (1.82, 0.125, 0.105, skin),
                (1.90, 0.116, 0.098, black),
                (1.96, 0.075, 0.075, black),
                (1.98, 0.0, 0.0, black),
            ],
        );
        body.tube(
            v(0.0, 1.81, 0.118),
            v(0.0, 1.75, 0.146),
            (0.018, 0.012),
            6,
            skin,
        );
        for side in [-1.0, 1.0] {
            body.tube(
                v(side * 0.031, 1.818, 0.122),
                v(side * 0.078, 1.828, 0.107),
                (0.006, 0.003),
                5,
                black,
            );
            body.tube(
                v(side * 0.030, 1.845, 0.118),
                v(side * 0.087, 1.85, 0.103),
                (0.009, 0.005),
                5,
                black,
            );
            body.profile(
                v(side * 0.12, 1.75, 0.0),
                8,
                &[
                    (0.0, 0.012, 0.015, skin),
                    (0.06, 0.018, 0.017, skin),
                    (0.09, 0.0, 0.0, skin),
                ],
            );
        }
        body.tube(
            v(-0.034, 1.703, 0.11),
            v(0.034, 1.703, 0.11),
            (0.003, 0.003),
            5,
            rgb(0x785f56),
        );

        // Separate long robe panels leave the boots visible when walking.
        for panel in 0..14 {
            let theta = panel as f32 * TAU / 14.0;
            let width = TAU / 14.0 * 0.95;
            let mut sections = Vec::new();
            for (index, (y, radius)) in [
                (1.07, 0.207),
                (0.90, 0.26),
                (0.65, 0.34),
                (0.38, 0.40),
                (0.17, 0.43),
            ]
            .into_iter()
            .enumerate()
            {
                let offset = 0.018 * (panel as f32 * 2.4 + index as f32).sin();
                let point = |angle: f32| {
                    v(
                        angle.sin() * (radius + offset),
                        y,
                        angle.cos() * (radius * 0.72 + offset),
                    )
                };
                sections.push((
                    point(theta - width * 0.5),
                    point(theta),
                    point(theta + width * 0.5),
                ));
            }
            let face = if panel == 0 || panel == 13 {
                ivory
            } else if panel % 3 == 0 {
                deep
            } else {
                jade
            };
            if panel == 0 || panel == 13 {
                sections.truncate(3);
            }
            for pair in sections.windows(2) {
                let [(a, b, c), (d, e, f)] = [pair[0], pair[1]];
                skirt.quad([a, d, e, b], (0.5, 1.0), face);
                skirt.quad([b, e, f, c], (0.5, 1.0), face);
                skirt.tube(c, f, (0.004, 0.004), 5, gold);
            }
            let (a, b, c) = sections[sections.len() - 1];
            skirt.tube(a, b, (0.006, 0.006), 5, gold);
            skirt.tube(b, c, (0.006, 0.006), 5, gold);
        }

        upper_sleeve.profile(
            v(0.0, 0.0, 0.0),
            20,
            &[
                (-1.0, 0.13, 0.12, jade),
                (-0.70, 0.15, 0.135, jade),
                (-0.20, 0.15, 0.14, jade),
                (0.04, 0.12, 0.11, jade),
                (0.10, 0.0, 0.0, jade),
            ],
        );
        lower_sleeve.profile(
            v(0.0, 0.0, 0.0),
            20,
            &[
                (-1.0, 0.19, 0.175, ivory),
                (-0.94, 0.205, 0.184, gold),
                (-0.83, 0.21, 0.18, jade),
                (-0.40, 0.16, 0.15, jade),
                (0.04, 0.125, 0.12, jade),
            ],
        );
        hand.profile(
            v(0.0, 0.0, 0.0),
            12,
            &[
                (-0.72, 0.030, 0.026, skin),
                (-0.28, 0.045, 0.032, skin),
                (0.05, 0.03, 0.025, skin),
            ],
        );
        for finger in 0..4 {
            let x = (finger as f32 - 1.5) * 0.016;
            hand.tube(
                v(x, -0.58, 0.015),
                v(x, -1.0 + (finger % 2) as f32 * 0.04, 0.025),
                (0.007, 0.005),
                6,
                skin,
            );
        }
        thigh.profile(
            v(0.0, 0.0, 0.0),
            16,
            &[
                (-1.0, 0.09, 0.10, deep),
                (-0.55, 0.11, 0.12, deep),
                (0.02, 0.13, 0.13, deep),
            ],
        );
        shin.profile(
            v(0.0, 0.0, 0.0),
            16,
            &[
                (-1.0, 0.065, 0.075, black),
                (-0.58, 0.077, 0.086, ivory),
                (-0.50, 0.08, 0.089, gold),
                (0.03, 0.09, 0.10, deep),
            ],
        );
        boot.profile(
            v(0.0, 0.0, 0.035),
            16,
            &[
                (-0.12, 0.085, 0.17, black),
                (-0.065, 0.095, 0.17, black),
                (0.03, 0.071, 0.09, black),
                (0.16, 0.067, 0.075, gold),
                (0.18, 0.0, 0.0, black),
            ],
        );

        let cap = [
            (1.77, 0.116, 0.103),
            (1.86, 0.134, 0.118),
            (1.94, 0.115, 0.102),
            (1.99, 0.065, 0.06),
            (2.01, 0.0, 0.0),
        ];
        for pair in cap.windows(2) {
            for i in 0..28 {
                let a = i as f32 * TAU / 28.0;
                let b = (i + 1) as f32 * TAU / 28.0;
                if pair[0].0 < 1.90 && ((a + b) * 0.5).cos() > 0.46 {
                    continue;
                }
                let point = |angle: f32, ring: (f32, f32, f32)| {
                    v(angle.sin() * ring.1, ring.0, angle.cos() * ring.2 - 0.011)
                };
                hair.quad(
                    [
                        point(a, pair[0]),
                        point(b, pair[0]),
                        point(b, pair[1]),
                        point(a, pair[1]),
                    ],
                    (0.3, 1.0),
                    black,
                );
            }
        }
        let tail = [
            v(0.0, 1.84, -0.13),
            v(0.02, 1.64, -0.23),
            v(0.07, 1.40, -0.28),
            v(0.13, 1.18, -0.32),
            v(0.16, 1.03, -0.35),
        ];
        for (index, pair) in tail.windows(2).enumerate() {
            hair.tube(
                pair[0],
                pair[1],
                (0.078 - index as f32 * 0.013, 0.061 - index as f32 * 0.013),
                12,
                black,
            );
        }
        hair.tube(
            v(-0.16, 1.96, -0.025),
            v(0.17, 1.96, -0.025),
            (0.011, 0.007),
            8,
            rgb(0xb5cbb0),
        );
        hair.torus(v(-0.17, 1.96, -0.02), 0.025, 0.008, 12, gold);

        ring.torus(v(0.0, 0.0, 0.0), 0.215, 0.034, 40, rgb(0x9dbda1));
        ring.torus(v(0.0, 0.0, -0.005), 0.171, 0.008, 40, gold);
        for i in 0..8 {
            let (s, c) = (i as f32 * TAU / 8.0).sin_cos();
            ring.torus(v(c * 0.214, s * 0.214, 0.027), 0.016, 0.005, 10, gold);
        }
        for arc in 0..2 {
            let mut glow = rgb(0x6db19c);
            glow.a = if arc == 0 { 115 } else { 65 };
            for i in 0..40 {
                let point = |step: usize| {
                    let a = step as f32 * TAU / 56.0 + arc as f32 * 1.7;
                    v(
                        a.cos() * (0.36 + arc as f32 * 0.035),
                        a.sin() * 0.13,
                        a.sin() * 0.29,
                    )
                };
                current.tube(point(i), point(i + 1), (0.008, 0.008), 5, glow);
            }
        }
        Self {
            body: body.upload(),
            skirt: skirt.upload(),
            hair: hair.upload(),
            upper_sleeve: upper_sleeve.upload(),
            lower_sleeve: lower_sleeve.upload(),
            hand: hand.upload(),
            thigh: thigh.upload(),
            shin: shin.upload(),
            boot: boot.upload(),
            ring: ring.upload(),
            current: current.upload(),
        }
    }

    pub fn draw(&self, cloth: Material, unlit: Material, player: &Player, pos: Point, time: f32) {
        let pose = crate::animation::sample(player, time);
        unsafe {
            let root = ffi::MatrixMultiply(
                ffi::MatrixRotateY(player.facing),
                ffi::MatrixTranslate(pos.x, 0.0, pos.z),
            );
            let body = ffi::MatrixMultiply(
                ffi::MatrixTranslate(0.0, -0.97, 0.0),
                ffi::MatrixRotateX(pose.body_pitch),
            );
            let body = ffi::MatrixMultiply(body, ffi::MatrixRotateY(pose.body_twist));
            let body =
                ffi::MatrixMultiply(body, ffi::MatrixTranslate(0.0, 0.97 + pose.body_y, 0.0));
            let body = ffi::MatrixMultiply(body, root);
            self.body.draw(cloth, body);
            let skirt = ffi::MatrixMultiply(ffi::MatrixRotateZ(pose.robe_swing), root);
            self.skirt.draw(cloth, skirt);
            let hair = ffi::MatrixMultiply(
                ffi::MatrixRotateZ((player.gait * 0.7).sin() * player.stride * 0.035),
                body,
            );
            self.hair.draw(cloth, hair);
            for leg in pose.legs {
                self.thigh.draw(cloth, bone(leg.root, leg.joint, root));
                self.shin.draw(cloth, bone(leg.joint, leg.end, root));
                self.boot.draw(
                    cloth,
                    ffi::MatrixMultiply(
                        ffi::MatrixTranslate(leg.end.x, leg.end.y, leg.end.z),
                        root,
                    ),
                );
            }
            for arm in pose.arms {
                self.upper_sleeve
                    .draw(cloth, bone(arm.root, arm.joint, root));
                self.lower_sleeve
                    .draw(cloth, bone(arm.joint, arm.end, root));
                let extension = ffi::Vector3Scale(
                    ffi::Vector3Normalize(ffi::Vector3Subtract(arm.end, arm.joint)),
                    0.14,
                );
                self.hand.draw(
                    cloth,
                    bone(arm.end, ffi::Vector3Add(arm.end, extension), root),
                );
            }
            let orbit = ffi::MatrixMultiply(
                ffi::MatrixRotateZ(time * 0.7),
                ffi::MatrixRotateY((time * 0.6).sin() * 0.15),
            );
            let ring = ffi::MatrixMultiply(
                orbit,
                ffi::MatrixTranslate(pose.ring.x, pose.ring.y, pose.ring.z),
            );
            let ring = ffi::MatrixMultiply(ring, root);
            self.ring.draw(cloth, ring);
            ffi::rlDisableDepthMask();
            ffi::BeginBlendMode(ffi::BlendMode::BLEND_ADDITIVE as i32);
            self.current.draw(unlit, ring);
            ffi::EndBlendMode();
            ffi::rlEnableDepthMask();
        }
    }

    pub fn draw_effects(&self, material: Material, player: &Player, time: f32) {
        unsafe {
            ffi::rlDisableDepthMask();
            ffi::BeginBlendMode(ffi::BlendMode::BLEND_ADDITIVE as i32);
            if player.cast > 0.05 {
                let scale = 0.5 + player.cast * 1.1;
                let pulse = ffi::MatrixMultiply(
                    ffi::MatrixScale(scale, 0.10, scale),
                    ffi::MatrixTranslate(player.pos.x, 0.06, player.pos.z),
                );
                self.current.draw(material, pulse);
            }
            for bolt in &player.bolts {
                let fade = (1.0 - bolt.age / 1.35).max(0.0);
                let facing = bolt.direction.x.atan2(bolt.direction.z);
                let scale = 0.45 + fade * 0.5;
                let transform = ffi::MatrixMultiply(
                    ffi::MatrixScale(scale, scale, scale),
                    ffi::MatrixRotateY(facing),
                );
                let transform = ffi::MatrixMultiply(transform, ffi::MatrixRotateZ(time * 4.0));
                let transform = ffi::MatrixMultiply(
                    transform,
                    ffi::MatrixTranslate(bolt.pos.x, 1.33, bolt.pos.z),
                );
                self.ring.draw(material, transform);
                self.current.draw(material, transform);
                for trail in 1..5 {
                    let d = trail as f32 * 0.12;
                    let center = v(
                        bolt.pos.x - bolt.direction.x * d,
                        1.33 + (time * 6.0 + trail as f32).sin() * 0.025,
                        bolt.pos.z - bolt.direction.z * d,
                    );
                    ffi::DrawSphereEx(
                        center,
                        0.045 * (1.0 - trail as f32 / 5.0) * fade,
                        5,
                        8,
                        ffi::Fade(rgb(0x85d5b2), fade * 0.65),
                    );
                }
            }
            ffi::EndBlendMode();
            ffi::rlEnableDepthMask();
        }
    }

    pub fn counts(&self) -> (u32, u32) {
        (
            17,
            self.body.triangles()
                + self.skirt.triangles()
                + self.hair.triangles()
                + 2 * self.upper_sleeve.triangles()
                + 2 * self.lower_sleeve.triangles()
                + 2 * self.hand.triangles()
                + 2 * self.thigh.triangles()
                + 2 * self.shin.triangles()
                + 2 * self.boot.triangles()
                + self.ring.triangles()
                + self.current.triangles(),
        )
    }
}

fn bone(
    from: raylib_sys::Vector3,
    to: raylib_sys::Vector3,
    root: raylib_sys::Matrix,
) -> raylib_sys::Matrix {
    unsafe {
        let delta = ffi::Vector3Subtract(to, from);
        let length = ffi::Vector3Length(delta).max(0.0001);
        let direction = ffi::Vector3Scale(delta, 1.0 / length);
        let down = v(0.0, -1.0, 0.0);
        let angle = ffi::Vector3DotProduct(down, direction)
            .clamp(-1.0, 1.0)
            .acos();
        let axis = if angle.sin().abs() < 0.0001 {
            v(1.0, 0.0, 0.0)
        } else {
            ffi::Vector3Normalize(ffi::Vector3CrossProduct(down, direction))
        };
        let local = ffi::MatrixMultiply(
            ffi::MatrixScale(1.0, length, 1.0),
            ffi::MatrixRotate(axis, angle),
        );
        let local = ffi::MatrixMultiply(local, ffi::MatrixTranslate(from.x, from.y, from.z));
        ffi::MatrixMultiply(local, root)
    }
}
