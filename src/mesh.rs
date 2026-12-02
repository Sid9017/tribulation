use crate::game::LANTERNS;
use raylib_sys::{self as ffi, Color, Material, Matrix, Mesh, Texture2D, Vector3};
use std::f32::consts::TAU;

pub const WHITE: Color = rgb(0xffffff);

pub const fn rgb(value: u32) -> Color {
    Color {
        r: (value >> 16) as u8,
        g: (value >> 8) as u8,
        b: value as u8,
        a: 255,
    }
}

pub const fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3 { x, y, z }
}

fn tone(color: Color, k: [f32; 3]) -> Color {
    Color {
        r: (f32::from(color.r) * k[0]).clamp(0.0, 255.0) as u8,
        g: (f32::from(color.g) * k[1]).clamp(0.0, 255.0) as u8,
        b: (f32::from(color.b) * k[2]).clamp(0.0, 255.0) as u8,
        a: color.a,
    }
}

#[derive(Default)]
pub struct Builder {
    vertices: Vec<f32>,
    uv: Vec<f32>,
    normals: Vec<f32>,
    colors: Vec<u8>,
    pub court_light: bool,
}

impl Builder {
    pub fn lit() -> Self {
        Self {
            court_light: true,
            ..Self::default()
        }
    }

    pub fn tri(&mut self, points: [Vector3; 3], uv: [(f32, f32); 3], colors: [Color; 3]) {
        let ab = unsafe { ffi::Vector3Subtract(points[1], points[0]) };
        let ac = unsafe { ffi::Vector3Subtract(points[2], points[0]) };
        let n = unsafe { ffi::Vector3Normalize(ffi::Vector3CrossProduct(ab, ac)) };
        let direction = (n.y * 0.80 - n.x * 0.48 + n.z * 0.28).max(0.0);
        for ((p, uv), color) in points.into_iter().zip(uv).zip(colors) {
            let color = if self.court_light {
                let mut light = [
                    0.39 + direction * 0.38,
                    0.43 + direction * 0.37,
                    0.49 + direction * 0.36,
                ];
                for lamp in LANTERNS {
                    let energy = (1.0
                        - ((p.x - lamp.x).powi(2) + (p.z - lamp.z).powi(2) + (p.y - 1.05).powi(2))
                            .sqrt()
                            / 3.2)
                        .max(0.0)
                        .powi(2);
                    light[0] += 1.55 * energy;
                    light[1] += 0.83 * energy;
                    light[2] += 0.25 * energy;
                }
                tone(color, light)
            } else {
                color
            };
            self.vertices.extend([p.x, p.y, p.z]);
            self.normals.extend([n.x, n.y, n.z]);
            self.uv.extend([uv.0, uv.1]);
            self.colors.extend([color.r, color.g, color.b, color.a]);
        }
    }

    pub fn quad(&mut self, [a, b, c, d]: [Vector3; 4], tile: (f32, f32), color: Color) {
        let (u, t) = tile;
        self.tri([a, b, c], [(0.0, t), (u, t), (u, 0.0)], [color; 3]);
        self.tri([a, c, d], [(0.0, t), (u, 0.0), (0.0, 0.0)], [color; 3]);
    }

    pub fn horizontal(&mut self, from: Vector3, to: Vector3, color: Color) {
        self.quad(
            [
                v(from.x, from.y, to.z),
                v(to.x, from.y, to.z),
                v(to.x, from.y, from.z),
                from,
            ],
            ((to.x - from.x) / 3.0, (to.z - from.z) / 3.0),
            color,
        );
    }

    pub fn block(&mut self, a: Vector3, b: Vector3, color: Color) {
        let w = (b.x - a.x) / 2.2;
        let d = (b.z - a.z) / 2.2;
        let h = (b.y - a.y) / 1.7;
        let la = v(a.x, a.y, b.z);
        let lb = v(b.x, a.y, b.z);
        let ra = v(a.x, a.y, a.z);
        let rb = v(b.x, a.y, a.z);
        let top = |p: Vector3| v(p.x, b.y, p.z);
        self.quad([la, lb, top(lb), top(la)], (w, h), color);
        self.quad([lb, rb, top(rb), top(lb)], (d, h), color);
        self.quad([rb, ra, top(ra), top(rb)], (w, h), color);
        self.quad([ra, la, top(la), top(ra)], (d, h), color);
        self.quad([top(la), top(lb), top(rb), top(ra)], (w, d), color);
    }

    pub fn profile(&mut self, center: Vector3, sides: usize, rings: &[(f32, f32, f32, Color)]) {
        for (j, pair) in rings.windows(2).enumerate() {
            let [lo, hi] = [pair[0], pair[1]];
            for i in 0..sides {
                let point = |k: usize, (y, rx, rz, _): (f32, f32, f32, Color)| {
                    let (s, c) = (k as f32 * TAU / sides as f32).sin_cos();
                    v(center.x + s * rx, center.y + y, center.z + c * rz)
                };
                let a = point(i, lo);
                let b = point(i + 1, lo);
                let c = point(i + 1, hi);
                let d = point(i, hi);
                let u0 = i as f32 / sides as f32;
                let u1 = (i + 1) as f32 / sides as f32;
                let y0 = 1.0 - j as f32 / (rings.len() - 1) as f32;
                let y1 = 1.0 - (j + 1) as f32 / (rings.len() - 1) as f32;
                let k = if self.court_light {
                    [1.0; 3]
                } else {
                    let side = 0.74 + 0.26 * ((u0 + u1) * 0.5 * TAU + 0.3).cos().max(0.0);
                    [side, side, side]
                };
                self.tri(
                    [a, b, c],
                    [(u0, y0), (u1, y0), (u1, y1)],
                    [tone(lo.3, k), tone(lo.3, k), tone(hi.3, k)],
                );
                self.tri(
                    [a, c, d],
                    [(u0, y0), (u1, y1), (u0, y1)],
                    [tone(lo.3, k), tone(hi.3, k), tone(hi.3, k)],
                );
            }
        }
    }

    pub fn tube(
        &mut self,
        from: Vector3,
        to: Vector3,
        radii: (f32, f32),
        sides: usize,
        color: Color,
    ) {
        let axis = unsafe { ffi::Vector3Normalize(ffi::Vector3Subtract(to, from)) };
        let reference = if axis.y.abs() > 0.9 {
            v(0.0, 0.0, 1.0)
        } else {
            v(0.0, 1.0, 0.0)
        };
        let u = unsafe { ffi::Vector3Normalize(ffi::Vector3CrossProduct(axis, reference)) };
        let w = unsafe { ffi::Vector3CrossProduct(axis, u) };
        let point = |center: Vector3, radius: f32, i: usize| {
            let (s, c) = (i as f32 * TAU / sides as f32).sin_cos();
            v(
                center.x + radius * (u.x * c + w.x * s),
                center.y + radius * (u.y * c + w.y * s),
                center.z + radius * (u.z * c + w.z * s),
            )
        };
        for i in 0..sides {
            self.quad(
                [
                    point(from, radii.0, i),
                    point(from, radii.0, i + 1),
                    point(to, radii.1, i + 1),
                    point(to, radii.1, i),
                ],
                (1.0, 1.0),
                color,
            );
        }
    }

    pub fn torus(
        &mut self,
        center: Vector3,
        radius: f32,
        thickness: f32,
        slices: usize,
        color: Color,
    ) {
        let point = |i: usize, j: usize| {
            let (s, c) = (i as f32 * TAU / slices as f32).sin_cos();
            let (t, r) = (j as f32 * TAU / 6.0).sin_cos();
            v(
                center.x + c * (radius + thickness * r),
                center.y + s * (radius + thickness * r),
                center.z + thickness * t,
            )
        };
        for i in 0..slices {
            for j in 0..6 {
                self.quad(
                    [
                        point(i, j),
                        point(i + 1, j),
                        point(i + 1, j + 1),
                        point(i, j + 1),
                    ],
                    (1.0, 1.0),
                    color,
                );
            }
        }
    }

    pub fn upload(self) -> Batch {
        unsafe fn copy<T: Copy>(source: &[T]) -> *mut T {
            let ptr: *mut T = unsafe { ffi::MemAlloc(std::mem::size_of_val(source) as u32) }.cast();
            assert!(!ptr.is_null());
            unsafe { std::ptr::copy_nonoverlapping(source.as_ptr(), ptr, source.len()) };
            ptr
        }
        unsafe {
            let mut mesh: Mesh = std::mem::zeroed();
            mesh.vertexCount = (self.vertices.len() / 3) as i32;
            mesh.triangleCount = mesh.vertexCount / 3;
            mesh.vertices = copy(&self.vertices);
            mesh.texcoords = copy(&self.uv);
            mesh.normals = copy(&self.normals);
            mesh.colors = copy(&self.colors);
            ffi::UploadMesh(&mut mesh, false);
            Batch(mesh)
        }
    }
}

pub struct Batch(Mesh);

impl Batch {
    pub fn draw(&self, material: Material, transform: Matrix) {
        unsafe { ffi::DrawMesh(self.0, material, transform) };
    }

    pub fn triangles(&self) -> u32 {
        self.0.triangleCount as u32
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        unsafe { ffi::UnloadMesh(self.0) }
    }
}

pub fn set_texture(material: &mut Material, texture: Texture2D) {
    unsafe {
        ffi::SetMaterialTexture(
            material,
            ffi::MaterialMapIndex::MATERIAL_MAP_ALBEDO as i32,
            texture,
        )
    };
}
