//! Small flat-shaded modelling toolkit. Primitives are transformed and lit in
//! model space, then submitted together. Even a detailed rider is one batch.
use crate::course::Course;
use macroquad::prelude::*;
use miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use std::f32::consts::TAU;

pub const VERTICES: usize = 12_000;
pub const INDICES: usize = 20_000;

pub fn rgb(hex: u32) -> Color {
    Color::from_hex(hex)
}

pub fn fade(mut c: Color, a: f32) -> Color {
    c.a *= a.clamp(0., 1.);
    c
}

pub fn shade(c: Color, light: f32) -> Color {
    Color::new(
        (c.r * light).min(1.),
        (c.g * light).min(1.),
        (c.b * light).min(1.),
        c.a,
    )
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

pub fn transform(pos: Vec3, rot: Quat) -> Mat4 {
    Mat4::from_rotation_translation(rot, pos)
}

pub fn rotate_x(angle: f32) -> Quat {
    Quat::from_rotation_x(angle)
}
pub fn rotate_y(angle: f32) -> Quat {
    Quat::from_rotation_y(angle)
}
pub fn rotate_z(angle: f32) -> Quat {
    Quat::from_rotation_z(angle)
}

/// Repeatable noise, so the forest and the snow stay put as the camera moves.
pub fn noise(seed: i32) -> f32 {
    let mut i = (seed as u32).wrapping_add(0x6d2b79f5);
    i = (i ^ (i >> 15)).wrapping_mul(i | 1);
    i ^= i.wrapping_add((i ^ (i >> 7)).wrapping_mul(i | 61));
    ((i ^ (i >> 14)) >> 8) as f32 / 16_777_216.
}

pub struct Batch {
    mesh: Mesh,
    pub pose: Mat4,
    pub flash: f32,
    pub opacity: f32,
    material: Material,
}

impl Batch {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("winter.vert"),
                fragment: include_str!("winter.frag"),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Fog", UniformType::Float4),
                    UniformDesc::new("Light", UniformType::Float4),
                ],
                ..Default::default()
            },
        )
        .expect("winter shaders");
        let mesh = Mesh {
            vertices: Vec::with_capacity(VERTICES),
            indices: Vec::with_capacity(INDICES),
            texture: None,
        };
        Self {
            mesh,
            pose: Mat4::IDENTITY,
            flash: 0.,
            opacity: 1.,
            material,
        }
    }

    pub fn start(&mut self, course: Course) {
        let (fog, light) = match course {
            Course::Sayan => (0x91bce9, vec4(1., 1., 1., 0.)),
            Course::Altai => (0xd08db0, vec4(1.03, 0.76, 0.81, 0.08)),
            Course::Ural => (0x2064a0, vec4(0.46, 0.76, 1.04, 0.14)),
        };
        let fog = rgb(fog);
        self.material
            .set_uniform("Fog", vec4(fog.r, fog.g, fog.b, 1. / 172.));
        self.material.set_uniform("Light", light);
        gl_use_material(&self.material);
    }

    pub fn end(&mut self) {
        self.flush();
        gl_use_default_material();
    }

    fn flush(&mut self) {
        if self.mesh.indices.is_empty() {
            return;
        }
        draw_mesh(&self.mesh);
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
    }

    pub fn at(&mut self, pose: Mat4, draw: impl FnOnce(&mut Self)) {
        let parent = self.pose;
        self.pose *= pose;
        draw(self);
        self.pose = parent;
    }

    fn reserve(&mut self) -> u16 {
        if self.mesh.vertices.len() + 4 >= VERTICES || self.mesh.indices.len() + 6 >= INDICES {
            self.flush();
        }
        self.mesh.vertices.len() as u16
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Color) {
        let ix = self.reserve();
        let color = fade(color, self.opacity);
        for p in [a, b, c] {
            self.mesh.vertices.push(Vertex::new2(
                self.pose.transform_point3(p),
                Vec2::ZERO,
                color,
            ));
        }
        self.mesh.indices.extend_from_slice(&[ix, ix + 1, ix + 2]);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: Color) {
        self.gradient([a, b, c, d], [color; 4]);
    }

    pub fn gradient(&mut self, corners: [Vec3; 4], colors: [Color; 4]) {
        let ix = self.reserve();
        for (p, c) in corners.into_iter().zip(colors) {
            self.mesh.vertices.push(Vertex::new2(
                self.pose.transform_point3(p),
                Vec2::ZERO,
                fade(c, self.opacity),
            ));
        }
        self.mesh
            .indices
            .extend_from_slice(&[ix, ix + 1, ix + 2, ix, ix + 2, ix + 3]);
    }

    fn lit(&self, n: Vec3, c: Color) -> Color {
        let n = self.pose.transform_vector3(n).normalize_or_zero();
        let light = (0.34 * n.x + 0.73 * n.y + 0.25 * n.z).max(-0.25);
        let tint = shade(c, 0.76 + 0.48 * light);
        let dark = Color::new(tint.r * 0.83, tint.g * 0.93, tint.b, tint.a);
        let col = mix(dark, tint, 0.6 + light);
        if self.flash > 0. {
            mix(col, rgb(0xffe4b0), self.flash)
        } else {
            col
        }
    }

    pub fn face(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: Color) {
        self.quad(a, b, c, d, self.lit((b - a).cross(d - a), color));
    }

    pub fn block(&mut self, p: Vec3, size: Vec3, color: Color) {
        let [x, y, z] = (size * 0.5).to_array();
        let a = p + vec3(-x, -y, -z);
        let b = p + vec3(x, -y, -z);
        let c = p + vec3(x, -y, z);
        let d = p + vec3(-x, -y, z);
        let up = Vec3::Y * size.y;
        self.quad(a, b, c, d, self.lit(Vec3::NEG_Y, color));
        self.quad(a + up, d + up, c + up, b + up, self.lit(Vec3::Y, color));
        for (u, v, n) in [
            (a, b, Vec3::NEG_Z),
            (b, c, Vec3::X),
            (c, d, Vec3::Z),
            (d, a, Vec3::NEG_X),
        ] {
            self.quad(u, u + up, v + up, v, self.lit(n, color));
        }
    }

    /// Profile rings are (height, x radius, z radius, z offset).
    pub fn hull(&mut self, pos: Vec3, profile: &[[f32; 4]], sides: usize, color: Color) {
        debug_assert!((3..=16).contains(&sides));
        let mut prev = [Vec3::ZERO; 16];
        let mut ring = prev;
        let step = TAU / sides as f32;
        let mut circle = [Vec2::ZERO; 16];
        for (i, p) in circle[..sides].iter_mut().enumerate() {
            *p = Vec2::from_angle((i as f32 + 0.5) * step);
        }
        for (k, &[y, rx, rz, z]) in profile.iter().enumerate() {
            let center = pos + vec3(0., y, z);
            for i in 0..sides {
                ring[i] = center + vec3(circle[i].x * rx, 0., circle[i].y * rz);
            }
            for i in 0..sides {
                let j = (i + 1) % sides;
                if k > 0 {
                    self.face(prev[i], ring[i], ring[j], prev[j], color);
                }
                if k == 0 || k + 1 == profile.len() {
                    let normal = if k == 0 { Vec3::NEG_Y } else { Vec3::Y };
                    self.tri(center, ring[i], ring[j], self.lit(normal, color));
                }
            }
            prev = ring;
        }
    }

    pub fn oval(&mut self, pos: Vec3, radii: Vec3, color: Color) {
        let [x, y, z] = radii.to_array();
        self.hull(
            pos,
            &[
                [-y, x * 0.47, z * 0.47, 0.],
                [-0.47 * y, x * 0.93, z * 0.93, 0.],
                [0.2 * y, x, z, 0.],
                [0.8 * y, x * 0.7, z * 0.7, 0.],
                [y, x * 0.4, z * 0.4, 0.],
            ],
            8,
            color,
        );
    }

    pub fn tube(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, color: Color) {
        let diff = b - a;
        let length = diff.length();
        if length < 0.00001 {
            return;
        }
        let rot = Quat::from_rotation_arc(Vec3::Y, diff / length);
        self.at(transform(a, rot), |g| {
            g.hull(
                Vec3::ZERO,
                &[[0., r0, r0, 0.], [length, r1, r1, 0.]],
                6,
                color,
            )
        });
    }

    /// Five-point insignia on a plane defined by two radius vectors.
    pub fn star(&mut self, center: Vec3, right: Vec3, up: Vec3, color: Color) {
        let p = |i: usize| {
            let (s, c) = (i as f32 * TAU / 10.).sin_cos();
            center + (right * s + up * c) * if i.is_multiple_of(2) { 1. } else { 0.43 }
        };
        for i in 0..10 {
            self.tri(center, p(i), p(i + 1), color);
        }
    }

    pub fn shadow(&mut self, p: Vec3, x: f32, z: f32, opacity: f32) {
        let mut prev = p + Vec3::X * x;
        for i in 1..=12 {
            let (sn, cs) = (i as f32 * TAU / 12.).sin_cos();
            let cur = p + vec3(cs * x, 0., sn * z);
            self.tri(p, prev, cur, fade(rgb(0x244978), opacity));
            prev = cur;
        }
    }
}
