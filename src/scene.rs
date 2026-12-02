use crate::{
    game::{
        Player, Point, Rect, ALTAR, BELL, CAMERA_AZIMUTH, COURT, GALLERY, LANTERNS, PARTITION,
        SPAWN,
    },
    mesh::{rgb, set_texture, v, Batch, Builder},
};
use raylib_sys::{self as ffi, Camera3D, Color, Material, Shader, Texture2D, Vector3};
use std::{f32::consts::TAU, ffi::CString};

const TEXTURES: [&[u8]; 7] = [
    include_bytes!("../assets/material-0.png"),
    include_bytes!("../assets/material-1.png"),
    include_bytes!("../assets/material-2.png"),
    include_bytes!("../assets/material-3.png"),
    include_bytes!("../assets/material-4.png"),
    include_bytes!("../assets/material-5.png"),
    include_bytes!("../assets/material-6.png"),
];

pub struct Scene {
    map: Vec<(Batch, Texture2D)>,
    material: Material,
    court_shader: Option<SceneShader>,
    terrain_shader: Option<SceneShader>,
    cloth_shader: Option<SceneShader>,
    untextured: Texture2D,
    landscape: Batch,
    shadow: Batch,
    glows: Batch,
    body: Batch,
    leg: Batch,
    arm: Batch,
    sword_arm: Batch,
    focus: Point,
}

impl Scene {
    pub fn new() -> Self {
        let map = build_court()
            .into_iter()
            .zip(TEXTURES)
            .map(|(builder, bytes)| {
                let tex = unsafe {
                    let image = ffi::LoadImageFromMemory(
                        c".png".as_ptr(),
                        bytes.as_ptr(),
                        bytes.len() as i32,
                    );
                    let mut tex = ffi::LoadTextureFromImage(image);
                    ffi::UnloadImage(image);
                    assert!(
                        ffi::IsTextureValid(tex),
                        "could not load an embedded court texture"
                    );
                    ffi::GenTextureMipmaps(&mut tex);
                    ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32);
                    ffi::SetTextureWrap(tex, ffi::TextureWrap::TEXTURE_WRAP_REPEAT as i32);
                    tex
                };
                (builder.upload(), tex)
            })
            .collect();
        let material = unsafe { ffi::LoadMaterialDefault() };
        let untextured = unsafe { (*material.maps).texture };
        let [body, leg, arm, sword_arm] = build_hero().map(Builder::upload);
        Self {
            map,
            material,
            court_shader: court_shader(),
            terrain_shader: SceneShader::load(
                "terrain",
                include_str!("shaders/terrain.vert"),
                include_str!("shaders/terrain.frag"),
            ),
            cloth_shader: SceneShader::load(
                "cloth",
                include_str!("shaders/cloth.vert"),
                include_str!("shaders/cloth.frag"),
            ),
            untextured,
            landscape: build_landscape().upload(),
            shadow: shadow().upload(),
            glows: lantern_glows().upload(),
            body,
            leg,
            arm,
            sword_arm,
            focus: SPAWN,
        }
    }

    pub fn follow(&mut self, pos: Point, dt: f32) {
        self.focus = self.focus.mix(pos, 1.0 - (-8.0 * dt).exp());
    }

    pub fn draw(&mut self, player: &Player, pos: Point, time: f32) {
        let (sin, cos) = CAMERA_AZIMUTH.sin_cos();
        let target = v(self.focus.x - 2.3, 0.12, self.focus.z - 2.2);
        let camera = Camera3D {
            target,
            position: v(
                target.x + 12.4 * sin,
                target.y + 16.0,
                target.z + 12.4 * cos,
            ),
            up: v(0.0, 1.0, 0.0),
            fovy: 42.0,
            projection: ffi::CameraProjection::CAMERA_PERSPECTIVE as i32,
        };
        unsafe {
            ffi::BeginMode3D(camera);
            let identity = ffi::MatrixIdentity();
            for program in [&self.court_shader, &self.terrain_shader, &self.cloth_shader]
                .into_iter()
                .flatten()
            {
                program.set_eye(camera.position);
            }
            for (index, (batch, tex)) in self.map.iter().enumerate() {
                set_texture(&mut self.material, *tex);
                let shader = if index == 0 {
                    &self.court_shader
                } else {
                    &self.terrain_shader
                };
                batch.draw(
                    material_with_shader(self.material, shader.as_ref()),
                    identity,
                );
            }
            set_texture(&mut self.material, self.untextured);
            self.landscape.draw(
                material_with_shader(self.material, self.terrain_shader.as_ref()),
                identity,
            );
            ffi::rlDisableDepthMask();
            self.shadow
                .draw(self.material, ffi::MatrixTranslate(pos.x, 0.021, pos.z));
            ffi::rlEnableDepthMask();
            let cloth = material_with_shader(self.material, self.cloth_shader.as_ref());
            let root = ffi::MatrixMultiply(
                ffi::MatrixRotateY(player.facing),
                ffi::MatrixTranslate(pos.x, 0.0, pos.z),
            );
            let stride = player.gait.sin() * player.stride;
            let bob = player.gait.cos().abs() * 0.044 * player.stride + time.sin() * 0.011;
            self.body.draw(
                cloth,
                ffi::MatrixMultiply(ffi::MatrixTranslate(0.0, bob, 0.0), root),
            );
            for (side, phase, arm) in [(-1.0, stride, &self.arm), (1.0, -stride, &self.sword_arm)] {
                let limb = |x, y, z, swing| {
                    let local = ffi::MatrixMultiply(
                        ffi::MatrixRotateX(swing),
                        ffi::MatrixTranslate(x, y, z),
                    );
                    ffi::MatrixMultiply(local, root)
                };
                self.leg
                    .draw(cloth, limb(side * 0.15, 0.89 + bob, 0.0, phase * 0.58));
                arm.draw(cloth, limb(side * 0.32, 1.47 + bob, 0.0, -phase * 0.32));
            }
            ffi::rlDisableDepthMask();
            ffi::BeginBlendMode(ffi::BlendMode::BLEND_ADDITIVE as i32);
            self.glows.draw(self.material, identity);
            ffi::EndBlendMode();
            ffi::rlEnableDepthMask();
            ffi::EndMode3D();
        }
    }

    pub fn counts(&self) -> (u32, u32) {
        let terrain: u32 = self.map.iter().map(|(mesh, _)| mesh.triangles()).sum();
        let triangles = terrain
            + self.landscape.triangles()
            + self.shadow.triangles()
            + self.glows.triangles()
            + self.body.triangles()
            + 2 * self.leg.triangles()
            + self.arm.triangles()
            + self.sword_arm.triangles();
        (self.map.len() as u32 + 8, triangles)
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        unsafe {
            for (_, texture) in &self.map {
                ffi::UnloadTexture(*texture);
            }
            ffi::UnloadMaterial(self.material);
        }
    }
}

struct SceneShader {
    program: Shader,
    eye: i32,
}

impl SceneShader {
    fn load(name: &str, vertex: &str, fragment: &str) -> Option<Self> {
        let version = if unsafe { ffi::rlGetVersion() } == ffi::rlGlVersion::RL_OPENGL_ES_30 as i32
        {
            "#version 300 es\nprecision highp float;\n"
        } else {
            "#version 330 core\n"
        };
        let vertex = CString::new([version, vertex].concat()).unwrap();
        let fragment = CString::new([version, fragment].concat()).unwrap();
        unsafe {
            let program = ffi::LoadShaderFromMemory(vertex.as_ptr(), fragment.as_ptr());
            if !ffi::IsShaderValid(program) || program.id == ffi::rlGetShaderIdDefault() {
                eprintln!("tribulation: {name} shader unavailable, using default material");
                return None;
            }
            let eye = ffi::GetShaderLocation(program, c"eye".as_ptr());
            Some(Self { program, eye })
        }
    }

    fn set_eye(&self, at: Vector3) {
        let position = [at.x, at.y, at.z];
        unsafe {
            ffi::SetShaderValue(
                self.program,
                self.eye,
                position.as_ptr().cast(),
                ffi::ShaderUniformDataType::SHADER_UNIFORM_VEC3 as i32,
            );
        }
    }
}

impl Drop for SceneShader {
    fn drop(&mut self) {
        unsafe { ffi::UnloadShader(self.program) };
    }
}

fn material_with_shader(mut material: Material, shader: Option<&SceneShader>) -> Material {
    if let Some(shader) = shader {
        material.shader = shader.program;
    }
    material
}

fn court_shader() -> Option<SceneShader> {
    let shader = SceneShader::load(
        "wet stone",
        include_str!("shaders/court.vert"),
        include_str!("shaders/court.frag"),
    )?;
    let lanterns = LANTERNS.map(|lamp| [lamp.x, lamp.z]);
    unsafe {
        let locations = ffi::GetShaderLocation(shader.program, c"lanterns[0]".as_ptr());
        ffi::SetShaderValueV(
            shader.program,
            locations,
            lanterns.as_ptr().cast(),
            ffi::ShaderUniformDataType::SHADER_UNIFORM_VEC2 as i32,
            lanterns.len() as i32,
        );
    }
    Some(shader)
}

fn rect_block(mesh: &mut Builder, r: Rect, low: f32, high: f32, tint: Color) {
    mesh.block(v(r.left, low, r.back), v(r.right, high, r.front), tint);
}

fn build_court() -> [Builder; 7] {
    let mut floor = Builder::lit();
    let mut stone = Builder::lit();
    let mut wood = Builder::lit();
    let mut roof = Builder::lit();
    let mut plaster = Builder::lit();
    let mut rock = Builder::lit();
    let mut bronze = Builder::lit();
    // Keep a continuous UV grid and tessellate for baked lighting around the lanterns.
    for iz in 0..44 {
        for ix in 0..48 {
            let x = COURT.left + ix as f32 * 0.5;
            let z = COURT.back + iz as f32 * 0.5;
            let points = [
                v(x, 0.0, z + 0.5),
                v(x + 0.5, 0.0, z + 0.5),
                v(x + 0.5, 0.0, z),
                v(x, 0.0, z),
            ];
            let uv = |p: Vector3| ((p.x + 12.0) / 4.3, (p.z + 11.0) / 4.3);
            let tint = |p: Vector3| {
                let distance = (p.z + 11.0).min(12.0 - p.x.abs()).min(11.0 - p.z);
                let near_wall = (distance / 1.6).clamp(0.0, 1.0);
                let obstruction =
                    [GALLERY, ALTAR, BELL, PARTITION]
                        .iter()
                        .fold(1.0_f32, |light, bounds| {
                            let dx = p.x - p.x.clamp(bounds.left, bounds.right);
                            let dz = p.z - p.z.clamp(bounds.back, bounds.front);
                            light.min(0.66 + 0.34 * (dx.hypot(dz) / 0.90).min(1.0))
                        });
                let shade = ((196.0 + 39.0 * near_wall) * obstruction) as u8;
                Color {
                    r: shade,
                    g: shade,
                    b: shade,
                    a: 255,
                }
            };
            floor.tri(
                [points[0], points[1], points[2]],
                [uv(points[0]), uv(points[1]), uv(points[2])],
                [tint(points[0]), tint(points[1]), tint(points[2])],
            );
            floor.tri(
                [points[0], points[2], points[3]],
                [uv(points[0]), uv(points[2]), uv(points[3])],
                [tint(points[0]), tint(points[2]), tint(points[3])],
            );
        }
    }
    rect_block(&mut rock, COURT, -6.4, -0.025, rgb(0x8d9295));
    cliff_rocks(&mut rock);
    for (rect, high) in [
        (Rect::new(-12.3, -11.1, -8.2, -10.75), 1.17),
        (Rect::new(-4.2, -11.1, 12.3, -10.75), 1.17),
        (Rect::new(-12.3, -11.15, -11.92, 11.33), 0.58),
        (Rect::new(11.92, -11.15, 12.32, 11.33), 0.48),
        (Rect::new(-12.3, 10.96, 12.32, 11.33), 0.39),
        (PARTITION, 0.68),
    ] {
        rect_block(&mut stone, rect, -0.08, high, rgb(0x969793));
        rect_block(
            &mut stone,
            Rect::new(
                rect.left - 0.11,
                rect.back - 0.11,
                rect.right + 0.11,
                rect.front + 0.11,
            ),
            high,
            high + 0.09,
            rgb(0xb9b5ad),
        );
    }
    for i in 0..9 {
        let x = -11.9 + 2.96 * i as f32;
        stone.block(
            v(x - 0.16, -0.03, 10.91),
            v(x + 0.16, 0.68, 11.30),
            rgb(0xa9a9a3),
        );
        stone.block(
            v(x - 0.22, 0.68, 10.84),
            v(x + 0.22, 0.80, 11.37),
            rgb(0xc3b9a9),
        );
    }
    for index in 0..8 {
        let x = -11.0 + index as f32 * 1.70;
        stone.block(v(x, 0.04, -10.84), v(x + 0.27, 1.19, -10.49), rgb(0xa5a6a1));
        stone.block(
            v(x - 0.06, 1.18, -10.91),
            v(x + 0.33, 1.29, -10.43),
            rgb(0xa7a296),
        );
    }
    for index in 0..4 {
        let base = 4.10 + index as f32 * 1.78;
        stone.block(
            v(base, 0.0, -6.91),
            v(base + 1.48, 0.10, -6.70),
            rgb(0xa09a90),
        );
        stone.block(
            v(base + 0.09, 0.10, -7.04),
            v(base + 1.39, 0.19, -6.81),
            rgb(0xaba496),
        );
    }
    rect_block(&mut stone, ALTAR, -0.01, 0.39, rgb(0x9a9791));
    rect_block(
        &mut stone,
        Rect::new(-2.79, -4.61, -0.08, -2.85),
        0.39,
        0.58,
        rgb(0xb1aaa0),
    );
    stone.block(v(-2.14, 0.56, -4.19), v(-0.81, 2.10, -3.63), rgb(0xb2afa7));
    stone.block(v(-2.02, 2.10, -4.10), v(-0.91, 2.26, -3.73), rgb(0xa39d90));
    rect_block(&mut stone, BELL, -0.01, 0.28, rgb(0x8c8c83));
    for x in [-10.51, -9.36] {
        wood.block(v(x, 0.28, 2.15), v(x + 0.24, 2.7, 2.47), rgb(0x9a7b61));
    }
    wood.block(v(-10.84, 2.56, 2.03), v(-8.87, 2.83, 2.58), rgb(0x806b58));
    rect_block(&mut stone, GALLERY, -0.01, 0.28, rgb(0xa6a29a));
    rect_block(
        &mut plaster,
        Rect::new(4.0, -10.62, 11.52, -10.29),
        0.28,
        2.95,
        rgb(0x9e8a7f),
    );
    rect_block(
        &mut plaster,
        Rect::new(4.0, -10.62, 4.32, -6.94),
        0.28,
        2.95,
        rgb(0xc4b6a4),
    );
    for i in 0..5 {
        let x = 4.03 + i as f32 * 1.83;
        stone.block(
            v(x - 0.07, 0.25, -7.3),
            v(x + 0.39, 0.48, -6.84),
            rgb(0xa7a29a),
        );
        wood.block(v(x, 0.48, -7.22), v(x + 0.24, 3.18, -6.98), rgb(0x9a7360));
        if i < 4 {
            for y in [0.67, 1.27, 2.57] {
                wood.block(
                    v(x + 0.21, y, -7.96),
                    v(x + 1.86, y + 0.075, -7.86),
                    rgb(0x897064),
                );
            }
            // Slatted wood infill behind the weathered gallery posts.
            for j in 0..7 {
                let x = x + 0.29 + j as f32 * 0.209;
                wood.block(v(x, 0.55, -8.04), v(x + 0.08, 2.74, -7.96), rgb(0x867467));
            }
        }
    }
    wood.block(v(3.67, 2.8, -7.43), v(11.84, 3.13, -6.86), rgb(0x877064));
    for i in 0..35 {
        let x = 3.58 + i as f32 * 0.242;
        wood.block(v(x, 2.96, -6.94), v(x + 0.095, 3.09, -6.46), rgb(0x80685a));
    }
    let roof_profile = [
        (-11.09, 2.99),
        (-10.62, 3.16),
        (-9.96, 3.46),
        (-8.96, 4.27),
        (-7.92, 3.46),
        (-7.24, 3.16),
        (-6.45, 3.02),
    ];
    for pair in roof_profile.windows(2) {
        let [(z0, y0), (z1, y1)] = [pair[0], pair[1]];
        let tint = rgb(0xc0c5d0);
        roof.quad(
            [
                v(3.49, y1 + 0.14, z1),
                v(12.08, y1 + 0.14, z1),
                v(12.08, y0 + 0.14, z0),
                v(3.49, y0 + 0.14, z0),
            ],
            (5.0, (z1 - z0) * 0.75),
            tint,
        );
        // Narrow supporting verge, so the roof silhouette reads from the camera.
        wood.quad(
            [
                v(12.08, y1 - 0.08, z1),
                v(12.08, y0 - 0.08, z0),
                v(12.08, y0 + 0.14, z0),
                v(12.08, y1 + 0.14, z1),
            ],
            (1.0, 0.2),
            rgb(0x8d7b6b),
        );
    }
    roof.block(v(3.38, 4.33, -9.03), v(12.22, 4.53, -8.83), rgb(0xc0bec2));
    roof.block(v(3.41, 4.49, -9.04), v(3.86, 4.73, -8.78), rgb(0xbab9be));
    roof.block(v(11.70, 4.49, -9.04), v(12.24, 4.73, -8.78), rgb(0xbab9be));
    for lamp in LANTERNS {
        stone.block(
            v(lamp.x - 0.20, 0.0, lamp.z - 0.20),
            v(lamp.x + 0.20, 0.16, lamp.z + 0.20),
            rgb(0xaea59a),
        );
        wood.block(
            v(lamp.x - 0.054, 0.15, lamp.z - 0.054),
            v(lamp.x + 0.054, 1.46, lamp.z + 0.054),
            rgb(0x82674e),
        );
        wood.block(
            v(lamp.x - 0.16, 1.38, lamp.z - 0.16),
            v(lamp.x + 0.16, 1.48, lamp.z + 0.16),
            rgb(0x936b50),
        );
    }
    build_gate(&mut stone, &mut wood, &mut roof, &mut plaster);
    bronze.profile(
        v(-9.91, 0.79, 2.31),
        18,
        &[
            (0.0, 0.55, 0.55, rgb(0x6f6453)),
            (0.08, 0.56, 0.56, rgb(0xb0a185)),
            (0.15, 0.50, 0.50, rgb(0x9b8d73)),
            (0.30, 0.39, 0.39, rgb(0xa49e86)),
            (0.97, 0.33, 0.33, rgb(0xaba592)),
            (1.12, 0.22, 0.22, rgb(0x878169)),
            (1.16, 0.08, 0.08, rgb(0xa2967d)),
            (1.36, 0.06, 0.06, rgb(0xb8a485)),
        ],
    );
    [floor, stone, wood, roof, plaster, rock, bronze]
}

fn build_gate(stone: &mut Builder, wood: &mut Builder, roof: &mut Builder, plaster: &mut Builder) {
    for x in [-8.19, -4.55] {
        stone.block(
            v(x - 0.11, -0.02, -10.93),
            v(x + 0.60, 0.53, -10.42),
            rgb(0xa6a19a),
        );
        plaster.block(v(x, 0.40, -11.26), v(x + 0.45, 2.78, -10.78), rgb(0xb3a08e));
        wood.block(
            v(x + 0.17, 0.43, -10.88),
            v(x + 0.40, 3.34, -10.54),
            rgb(0x956753),
        );
        wood.block(
            v(x - 0.17, 2.60, -11.29),
            v(x + 0.61, 2.83, -10.42),
            rgb(0x9a745e),
        );
        wood.block(
            v(x - 0.30, 2.82, -11.29),
            v(x + 0.78, 3.00, -10.42),
            rgb(0x816858),
        );
    }
    for (x, tint) in [(-7.76, 0x59463b), (-6.18, 0x685144)] {
        wood.block(v(x, 0.04, -11.12), v(x + 1.54, 2.73, -10.89), rgb(tint));
        for y in [0.46, 1.38, 2.29] {
            wood.block(
                v(x, y, -10.90),
                v(x + 1.54, y + 0.12, -10.82),
                rgb(0x876651),
            );
        }
    }
    wood.block(
        v(-8.47, 2.71, -11.35),
        v(-3.84, 2.97, -10.42),
        rgb(0x8d6756),
    );
    let eaves = [(-9.0, 0.46), (-8.43, 0.09), (-4.12, 0.09), (-3.45, 0.45)];
    let profile = [
        (-11.97, 3.02),
        (-11.40, 3.18),
        (-10.94, 3.83),
        (-10.42, 3.22),
        (-9.87, 3.02),
    ];
    for span in eaves.windows(2) {
        let [(x0, h0), (x1, h1)] = [span[0], span[1]];
        for segment in profile.windows(2) {
            let [(z0, y0), (z1, y1)] = [segment[0], segment[1]];
            roof.quad(
                [
                    v(x0, y1 + h0, z1),
                    v(x1, y1 + h1, z1),
                    v(x1, y0 + h1, z0),
                    v(x0, y0 + h0, z0),
                ],
                ((x1 - x0) * 0.7, (z1 - z0) * 0.87),
                rgb(0xc0c5d0),
            );
        }
        roof.block(
            v(x0, 3.87 + h0, -11.00),
            v(x1, 4.02 + h0, -10.88),
            rgb(0xa8a9ae),
        );
    }
}

fn floor_carving(mesh: &mut Builder) {
    let center = (3.9, -1.92);
    let point = |theta: f32, radius: f32| {
        v(
            center.0 + theta.sin() * radius,
            0.009,
            center.1 + theta.cos() * radius,
        )
    };
    let mut groove = rgb(0x171b1f);
    groove.a = 105;
    for radius in [0.81, 1.00, 1.56, 1.71] {
        for slice in 0..56 {
            let a = slice as f32 * TAU / 56.0;
            let b = (slice + 1) as f32 * TAU / 56.0;
            mesh.quad(
                [
                    point(a, radius),
                    point(b, radius),
                    point(b, radius - 0.028),
                    point(a, radius - 0.028),
                ],
                (1.0, 1.0),
                groove,
            );
        }
    }
    for mark in 0..8 {
        let heading = (mark as f32 + 0.5) * TAU / 8.0;
        for line in 0..3 {
            let radius = 1.12 + line as f32 * 0.12;
            let ranges: &[(f32, f32)] = if (mark >> line) & 1 == 1 {
                &[(-0.21, 0.21)]
            } else {
                &[(-0.21, -0.035), (0.035, 0.21)]
            };
            for &(from, to) in ranges {
                mesh.quad(
                    [
                        point(heading + from, radius),
                        point(heading + to, radius),
                        point(heading + to, radius - 0.041),
                        point(heading + from, radius - 0.041),
                    ],
                    (1.0, 1.0),
                    groove,
                );
            }
        }
    }
}

fn cliff_rocks(rock: &mut Builder) {
    for side in 0..4 {
        for i in 0..19 {
            let along = -12.0 + i as f32 * 1.38;
            let (x, z) = match side {
                0 => (along, 11.96),
                1 => (12.51, along),
                2 => (along, -11.66),
                _ => (-12.53, along),
            };
            let width = 0.66 + (i * 19 % 7) as f32 * 0.12;
            let crest = 4.9 + ((i * 29 + side * 11) % 17) as f32 * 0.16;
            rock.profile(
                v(x, -7.45, z),
                7,
                &[
                    (0.0, width * 1.58, width * 1.71, rgb(0x59626b)),
                    (crest * 0.51, width * 1.34, width * 1.23, rgb(0x7b7f7e)),
                    (crest * 0.92, width * 0.70, width * 0.84, rgb(0xa3a399)),
                    (crest, width * 0.49, width * 0.37, rgb(0x8f998c)),
                    (crest + 0.13, 0.0, 0.0, rgb(0x849186)),
                ],
            );
        }
    }
    for (row, z) in [-17.7, -25.9].into_iter().enumerate() {
        for i in 0..12 {
            let x = -24.0 + i as f32 * 4.25;
            let top = 7.9 + ((i * 23 + row * 13) % 13) as f32 * 0.39;
            rock.profile(
                v(x, -11.0, z),
                9,
                &[
                    (0.0, 4.88, 2.92, rgb(0x46545b)),
                    (top * 0.75, 2.96, 1.85, rgb(0x78868a)),
                    (top, 1.31, 1.22, rgb(0x8b9595)),
                    (top + 0.34, 0.0, 0.0, rgb(0x98a29e)),
                ],
            );
        }
    }
}

fn build_landscape() -> Builder {
    let mut mesh = Builder::default();
    // Layered falloff on the sheer rock below the terrace, with a muted mountain floor.
    mesh.horizontal(v(-95.0, -10.1, -95.0), v(95.0, -10.1, 95.0), rgb(0x4b565a));
    let mut seed = 8735u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as f32 / 65_535.0
    };
    for lamp in LANTERNS {
        let c = v(lamp.x, 1.00, lamp.z);
        mesh.profile(
            c,
            8,
            &[
                (0.0, 0.09, 0.09, rgb(0x7c3f27)),
                (0.07, 0.142, 0.142, rgb(0xd47638)),
                (0.20, 0.16, 0.16, rgb(0xffce79)),
                (0.32, 0.122, 0.122, rgb(0xfcb55e)),
                (0.36, 0.079, 0.079, rgb(0xb16736)),
            ],
        );
        mesh.block(
            v(lamp.x - 0.11, 0.97, lamp.z - 0.11),
            v(lamp.x + 0.11, 1.02, lamp.z + 0.11),
            rgb(0x46302a),
        );
    }
    for _ in 0..76 {
        let x = if rand() < 0.40 {
            -11.9 + rand() * 23.8
        } else {
            -11.78 + rand() * 0.74
        };
        let z = if x > -10.9 {
            -10.55 + rand() * 0.62
        } else {
            -10.5 + rand() * 21.0
        };
        let radius = 0.08 + rand() * 0.23;
        let height = 0.04 + rand() * 0.16;
        mesh.profile(
            v(x, 0.008, z),
            5,
            &[
                (0.0, radius, radius * 0.63, rgb(0x42444a)),
                (height * 0.72, radius * 0.69, radius * 0.51, rgb(0x666562)),
                (height, 0.0, 0.0, rgb(0x85837c)),
            ],
        );
        for stem in 0..3 {
            let x = x + (stem as f32 - 1.0) * 0.085;
            let length = 0.12 + rand() * 0.23;
            let leaf = [rgb(0x41453d), rgb(0x535746), rgb(0x737155)];
            let a = v(x - 0.034, 0.015, z + 0.06);
            let b = v(x + 0.045, 0.08, z - 0.041);
            let c = v(x + 0.017, length, z - 0.079);
            mesh.tri([b, a, c], [(0.0, 0.0); 3], leaf);
        }
    }
    for _ in 0..245 {
        let x = -11.8 + rand() * 23.6;
        let z = -10.8 + rand() * 21.6;
        let edge = x.abs() > 9.2 || z.abs() > 8.0;
        let scale = if edge { 0.14 } else { 0.07 };
        let length = (0.6 + rand()) * scale;
        let high = rand() * scale * 0.4;
        let color = [rgb(0x6d4b36), rgb(0x815b43), rgb(0x625746), rgb(0x605d3f)]
            [(rand() * 4.0).min(3.0) as usize];
        mesh.tri(
            [
                v(x, 0.013, z + length),
                v(x + length, 0.013, z),
                v(x + 0.007, 0.013 + high, z - length),
            ],
            [(0.0, 0.0); 3],
            [color; 3],
        );
    }
    floor_carving(&mut mesh);
    maple(&mut mesh, v(-12.57, -0.85, 6.7));
    maple(&mut mesh, v(12.61, -0.80, 8.8));
    maple(&mut mesh, v(-12.99, -0.55, -7.95));
    mesh
}

fn maple(mesh: &mut Builder, origin: Vector3) {
    let local = |x, y, z| v(origin.x + x, origin.y + y, origin.z + z);
    let bark = rgb(0x4c392e);
    let bark_light = rgb(0x74604b);
    let trunk = [
        local(0.0, 0.0, 0.0),
        local(-0.15, 0.9, -0.11),
        local(0.06, 1.7, -0.23),
        local(0.45, 2.68, -0.35),
    ];
    for (i, pair) in trunk.windows(2).enumerate() {
        let w = 0.15 - i as f32 * 0.035;
        twig(mesh, pair[0], pair[1], w, bark, bark_light);
    }
    for (i, (x, y, z)) in [
        (-1.03, 2.14, 0.03),
        (0.98, 2.69, -0.37),
        (0.09, 2.80, -1.24),
        (0.84, 2.20, 1.01),
        (-0.61, 2.45, 0.85),
    ]
    .into_iter()
    .enumerate()
    {
        let a = trunk[1 + (i % 2)];
        let b = local(x * 0.53, y - 0.34, z * 0.70);
        let end = local(x, y, z);
        twig(mesh, a, b, 0.065, bark, bark_light);
        twig(mesh, b, end, 0.04, bark_light, bark);
        for j in 0..54 {
            let turn = (j * 29 % 57) as f32 * TAU / 57.0;
            let spread = 0.15 + (j * 17 % 31) as f32 * 0.022;
            let center = v(
                end.x + spread * turn.sin(),
                end.y + (j * 11 % 19) as f32 * 0.027,
                end.z + spread * turn.cos(),
            );
            let r = 0.088 + (j * 13 % 9) as f32 * 0.012;
            let tint = [rgb(0x734838), rgb(0x8c503a), rgb(0x9e6146), rgb(0x593e32)][(j + i) % 4];
            mesh.tri(
                [
                    v(center.x - r, center.y, center.z + r),
                    v(center.x + r, center.y + 0.04, center.z),
                    v(center.x, center.y - 0.06, center.z - r),
                ],
                [(0.0, 0.0); 3],
                [tint; 3],
            );
        }
    }
}

fn twig(mesh: &mut Builder, a: Vector3, b: Vector3, width: f32, bark: Color, light: Color) {
    let offset = |p: Vector3, theta: f32, radius: f32| {
        v(p.x + theta.cos() * radius, p.y, p.z + theta.sin() * radius)
    };
    for i in 0..5 {
        let s = i as f32 * TAU / 5.0;
        let t = (i + 1) as f32 * TAU / 5.0;
        mesh.quad(
            [
                offset(a, s, width),
                offset(a, t, width),
                offset(b, t, width * 0.59),
                offset(b, s, width * 0.59),
            ],
            (1.0, 1.0),
            if i == 0 || i == 4 { light } else { bark },
        );
    }
}

fn lantern_glows() -> Builder {
    let mut mesh = Builder::default();
    let (sin, cos) = CAMERA_AZIMUTH.sin_cos();
    let mut amber = rgb(0xf39144);
    amber.a = 27;
    let mut edge = amber;
    edge.a = 0;
    for lamp in LANTERNS {
        let center = v(lamp.x + sin * 0.19, 1.31, lamp.z + cos * 0.19);
        let point = |step: usize, radius: f32| {
            let (y, x) = (step as f32 * TAU / 16.0).sin_cos();
            v(
                center.x + cos * x * radius,
                center.y + y * radius,
                center.z - sin * x * radius,
            )
        };
        for i in 0..16 {
            let outer = [point(i, 0.69), point(i + 1, 0.69)];
            let inner = [point(i, 0.22), point(i + 1, 0.22)];
            mesh.tri([center, inner[0], inner[1]], [(0.0, 0.0); 3], [amber; 3]);
            mesh.tri(
                [inner[0], outer[0], outer[1]],
                [(0.0, 0.0); 3],
                [amber, edge, edge],
            );
            mesh.tri(
                [inner[0], outer[1], inner[1]],
                [(0.0, 0.0); 3],
                [amber, edge, amber],
            );
        }
    }
    mesh
}

fn shadow() -> Builder {
    let mut mesh = Builder::default();
    let mut dark = rgb(0x101319);
    dark.a = 89;
    let mut clear = dark;
    clear.a = 0;
    for i in 0..20 {
        let point = |k: usize, r: f32| {
            let (sin, cos) = (k as f32 * TAU / 20.0).sin_cos();
            v(sin * r * 0.67, 0.0, cos * r * 0.46)
        };
        let a = point(i, 1.0);
        let b = point(i + 1, 1.0);
        let c = point(i + 1, 0.44);
        let d = point(i, 0.44);
        mesh.tri([a, b, c], [(0.0, 0.0); 3], [clear, clear, dark]);
        mesh.tri([a, c, d], [(0.0, 0.0); 3], [clear, dark, dark]);
        mesh.tri([d, c, v(0.0, 0.0, 0.0)], [(0.0, 0.0); 3], [dark; 3]);
    }
    mesh
}

fn build_hero() -> [Builder; 4] {
    let mut body = Builder::default();
    let mut leg = Builder::default();
    let mut arm = Builder::default();
    let mut sword_arm = Builder::default();
    let robe = rgb(0x43506a);
    let seam = rgb(0x606980);
    let sash = rgb(0x9b4a3a);
    let cape = rgb(0xb8ad93);
    let skin = rgb(0xac886d);
    let hair = rgb(0x26252a);
    let boot = rgb(0x352f31);
    body.profile(
        v(0.0, 0.0, 0.0),
        12,
        &[
            (0.61, 0.31, 0.215, seam),
            (0.68, 0.335, 0.21, robe),
            (1.02, 0.20, 0.147, robe),
            (1.10, 0.205, 0.16, sash),
            (1.19, 0.212, 0.16, sash),
            (1.47, 0.30, 0.18, robe),
            (1.57, 0.30, 0.175, cape),
            (1.66, 0.105, 0.09, cape),
            (1.71, 0.08, 0.08, skin),
        ],
    );
    body.profile(
        v(0.0, 0.0, 0.024),
        12,
        &[
            (1.64, 0.069, 0.068, skin),
            (1.69, 0.101, 0.088, skin),
            (1.80, 0.115, 0.104, skin),
            (1.862, 0.109, 0.098, hair),
            (1.906, 0.069, 0.075, hair),
            (1.93, 0.0, 0.0, hair),
        ],
    );
    body.profile(
        v(0.0, 0.0, -0.022),
        9,
        &[
            (1.88, 0.00, 0.00, hair),
            (1.93, 0.067, 0.076, hair),
            (1.995, 0.043, 0.040, hair),
            (2.02, 0.0, 0.0, hair),
        ],
    );
    for side in [-1.0, 1.0] {
        let hip = v(side * 0.18, 1.13, -0.13);
        let hem = v(side * 0.24, 0.48 + 0.06 * side, -0.34);
        let fold = v(side * 0.13, 0.74, -0.285);
        let outer = v(side * 0.35, 0.59, -0.265);
        let strip = [hip, hem, fold, outer];
        for order in [[0, 1, 2], [0, 2, 3], [2, 1, 0], [3, 2, 0]] {
            body.tri(
                order.map(|i| strip[i]),
                [(0.0, 0.0), (0.5, 0.88), (1.0, 1.0)],
                [robe, rgb(0x343c53), seam],
            );
        }
    }
    let scarf = [
        v(-0.16, 1.63, -0.11),
        v(-0.28, 1.43, -0.20),
        v(-0.13, 1.40, -0.43),
        v(0.035, 1.51, -0.29),
    ];
    body.quad(scarf, (1.0, 1.0), rgb(0xc9c5b1));
    body.quad(
        [scarf[3], scarf[2], scarf[1], scarf[0]],
        (1.0, 1.0),
        rgb(0x9d9a8a),
    );
    leg.profile(
        v(0.0, 0.0, 0.0),
        8,
        &[
            (-0.885, 0.09, 0.12, boot),
            (-0.80, 0.104, 0.16, boot),
            (-0.60, 0.085, 0.078, boot),
            (-0.48, 0.098, 0.093, seam),
            (-0.34, 0.104, 0.105, robe),
            (0.0, 0.14, 0.138, robe),
            (0.05, 0.0, 0.0, robe),
        ],
    );
    for limb in [&mut arm, &mut sword_arm] {
        limb.profile(
            v(0.0, 0.0, 0.0),
            8,
            &[
                (-0.61, 0.041, 0.043, skin),
                (-0.53, 0.069, 0.064, skin),
                (-0.45, 0.084, 0.073, seam),
                (-0.34, 0.085, 0.080, robe),
                (-0.18, 0.114, 0.111, robe),
                (0.036, 0.12, 0.112, cape),
                (0.10, 0.0, 0.0, cape),
            ],
        );
    }
    sword_arm.block(
        v(-0.025, -0.555, -0.105),
        v(0.025, -0.51, 0.28),
        rgb(0x615445),
    );
    sword_arm.block(
        v(-0.11, -0.565, 0.055),
        v(0.11, -0.505, 0.116),
        rgb(0x918674),
    );
    sword_arm.block(
        v(-0.044, -0.547, -0.64),
        v(0.044, -0.527, 0.062),
        rgb(0xa1b0b7),
    );
    [body, leg, arm, sword_arm]
}
