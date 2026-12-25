mod bear;
mod drop;
pub mod geometry;
mod mountain;
mod rider;

use crate::{
    course::{Course, Kind},
    input::View,
    run::{Phase, Run, SHOT_TIME},
};
use geometry::*;
use macroquad::prelude::*;
use mountain::{slope, world};
use std::collections::VecDeque;

pub struct Scene {
    geometry: Batch,
    skies: [Texture2D; 3],
    trail: VecDeque<Option<Vec3>>,
}

pub fn picture(bytes: &[u8]) -> Texture2D {
    Texture2D::from_file_with_format(bytes, Some(ImageFormat::Jpeg))
}

impl Scene {
    pub fn new() -> Self {
        Self {
            geometry: Batch::new(),
            skies: [
                picture(include_bytes!("../../assets/art/sayan.jpg")),
                picture(include_bytes!("../../assets/art/altai.jpg")),
                picture(include_bytes!("../../assets/art/ural.jpg")),
            ],
            trail: VecDeque::with_capacity(48),
        }
    }

    pub fn track(&mut self, run: &Run) {
        if run.phase != Phase::Ride {
            self.trail.clear();
            return;
        }
        if run.flight.airborne() {
            if self.trail.back().is_some_and(Option::is_some) {
                self.trail.push_back(None);
            }
        } else if !matches!(self.trail.back(),Some(Some(p)) if (-p.z-run.s).abs()<0.28) {
            self.trail
                .push_back(Some(world(run.course, run.s, run.x, 0.045)));
        }
        while self.trail.len() > 40 {
            self.trail.pop_front();
        }
    }

    pub fn draw(&mut self, r: &Run, v: View) -> Option<Vec2> {
        let c = r.course;
        let chase = camera(r, v);
        let drop = (r.phase == Phase::Drop).then(|| drop::DropShot::new(r, &chase, v.w / v.h));
        let cam = drop.as_ref().map_or(&chase, |d| &d.camera);
        let view = (cam.target - cam.position).normalize();
        let panorama = &self.skies[c as usize];
        let wide = (v.w * 1.3).max(v.h * 2.37);
        let high = wide / 3.;
        let offset = 0.5 * (v.w - wide) - view.x * wide * 0.141;
        let top = (v.h * (0.41 + view.y * 0.12) - high * 0.67).min(0.);
        // The sky blends into the same haze as the valley floor even when
        // looking almost horizontally from the helicopter door.
        let vertex = |x: f32, y: f32, alpha: f32| {
            Vertex::new(
                offset + x * wide,
                top + y * high,
                0.,
                x,
                y,
                fade(WHITE, alpha),
            )
        };
        draw_mesh(&Mesh {
            vertices: vec![
                vertex(0., 0., 1.),
                vertex(1., 0., 1.),
                vertex(1., 0.77, 1.),
                vertex(0., 0.77, 1.),
                vertex(1., 1., 0.),
                vertex(0., 1., 0.),
            ],
            indices: vec![0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5],
            texture: Some(panorama.clone()),
        });

        set_camera(cam);
        let g = &mut self.geometry;
        g.start(c);
        mountain::mountain(g, r);
        let mut prev = None;
        for &pos in &self.trail {
            if let (Some(p), Some(q)) = (prev, pos) {
                let dx = Vec3::X * 0.118;
                g.quad(p - dx, q - dx, q + dx, p + dx, rgb(0xb4d1e9));
                let offset = Vec3::X * 0.167;
                g.quad(p + dx, q + dx, q + offset, p + offset, WHITE);
            }
            prev = pos;
        }
        if let Some(d) = &drop {
            d.draw(g, r);
        } else {
            let muzzle = rider::rider(g, r);
            effects(g, r, muzzle);
        }
        objects(g, r);
        g.end();
        set_default_camera();

        let mut target = None;
        if let Some(i) = r.target {
            let obj = r.objects[i];
            let p = world(c, obj.s, obj.x, 1.23);
            let clip = chase.matrix() * p.extend(1.);
            if clip.w > 0. {
                target = Some(vec2(
                    0.5 * v.w * (1. + clip.x / clip.w),
                    0.5 * v.h * (1. - clip.y / clip.w),
                ));
            }
        }
        target
    }
}

fn camera(r: &Run, v: View) -> Camera3D {
    let c = r.course;
    let s = r.s;
    let air = r.flight.height + r.ramp_rise;
    let compact = (1.33 - v.w / v.h).clamp(0., 0.95);
    let dir = (c.center(s + 15.) - c.center(s - 4.)) / 19.;
    let grade = (c.height(s + 14.) - c.height(s - 6.)) / 20.;
    let zoom = if r.boost > 0. {
        (r.boost * 2.).min(1.)
    } else {
        0.
    };
    let fov = (54. + r.speed * 0.19 + compact * 19. + zoom * 4.).to_radians();
    let jolt = (r.hurt - 1.49).max(0.) * 0.35;
    let wobble = if r.boost > 0. {
        (r.time * 5.7).sin() * 0.035
    } else {
        0.
    };
    let dz = 4.88 + air * 0.48 + compact * 0.66;
    let back = Vec3::new(-dir, 0., 1.).normalize() * dz;
    let center = world(c, s, r.x, 0.);
    let position = center
        + back
        + vec3(
            -r.lean * 0.74 + (s * 13.).sin() * jolt,
            3.36 - grade * 2.18 + air * 0.75 + 0.19 * compact + (s * 11.5).cos() * jolt,
            0.,
        );
    let target = center
        + vec3(
            dir * 1.8 + r.lean * 0.33 - r.x * 0.079,
            1.41 - 2.63 * grade.abs() + air * 0.66,
            -1.8,
        );
    Camera3D {
        position,
        target,
        up: vec3(-r.lean * 0.067 + wobble, 1., 0.).normalize(),
        fovy: fov,
        z_near: 0.11,
        z_far: 350.,
        ..Default::default()
    }
}

fn objects(g: &mut Batch, r: &Run) {
    let c = r.course;
    for obj in r.objects.iter().rev() {
        let s = obj.s;
        if !(-8.0..151.0).contains(&(s - r.s)) {
            continue;
        }
        let x = obj.x;
        // Fade nearby obstructions between the board and chase camera. Drawing
        // these after the rider keeps him visible through the final branches.
        if matches!(obj.kind, Kind::Pine | Kind::Rock) && s < r.s + 0.62 {
            let behind = ((r.s + 0.62 - s) / 1.85).clamp(0., 1.);
            let in_way = (2.6 - (x - r.x).abs()).clamp(0., 1.);
            g.opacity = 1. - behind * in_way;
            if g.opacity <= 0. {
                g.opacity = 1.;
                continue;
            }
        }
        let p = world(c, s, x, 0.);
        let rot = slope(c, s) * rotate_y(-c.heading(s).atan());
        match obj.kind {
            Kind::Pine => {
                g.at(transform(p + Vec3::Y * 0.07, rot), |g| {
                    g.shadow(vec3(-0.41, 0., 0.28), 1.97, 1.05, 0.34)
                });
                mountain::pine(g, p, 5.2, s as i32, true);
            }
            Kind::Rock => {
                g.at(transform(p + Vec3::Y * 0.055, rot), |g| {
                    g.shadow(vec3(-0.25, 0., 0.04), 1.61, 1.19, 0.39)
                });
                mountain::rock(g, p, 1.);
            }
            Kind::Log => g.at(transform(p, slope(c, s)), mountain::log),
            Kind::Ramp => {
                // Keep the entire lip at the distance used by the simulation.
                let dz = vec3(-c.heading(s), -c.grade(s), 1.);
                let frame = Mat4::from_cols(Vec4::X, Vec4::Y, dz.extend(0.), p.extend(1.));
                g.at(frame, mountain::ramp);
            }
            Kind::Star(y) if !obj.spent => mountain::pickup(g, p + Vec3::Y * y, false, r.time),
            Kind::Bottle if !obj.spent => mountain::pickup(g, p + Vec3::Y * 1.05, true, r.time),
            Kind::Bear if !obj.spent => bear::bear(g, r, obj),
            _ => (),
        }
        g.opacity = 1.;
    }
}

fn effects(g: &mut Batch, r: &Run, muzzle: Vec3) {
    let c = r.course;
    if r.cooldown > SHOT_TIME - 0.078 {
        if let Some(beam) = r.beam {
            let end = world(c, beam.s, beam.x, beam.height);
            let dir = (end - muzzle).normalize_or_zero();
            g.tube(muzzle, muzzle + dir * 0.36, 0.13, 0.018, rgb(0xff8c0a));
            g.oval(muzzle + dir * 0.06, Vec3::splat(0.092), rgb(0xffffc8));
            let phase = (SHOT_TIME - r.cooldown) / 0.078;
            let a = muzzle.lerp(end, phase * phase);
            g.tube(a, end, 0.012, 0.031, fade(rgb(0xffe75f), 0.92));
            if beam.hit {
                for i in 0..9 {
                    let dir = vec3(noise(i) - 0.5, noise(i + 9) - 0.5, noise(i + 18) - 0.5);
                    g.tube(
                        end + dir * phase,
                        end + dir * (phase + 0.49),
                        0.086,
                        0.01,
                        rgb(0xffc21d),
                    );
                }
            }
        }
    }
    if r.flight.airborne() {
        return;
    }
    // Snow spray kicked up by the edge, with a wider burst on landing.
    let power = 0.39 + r.lean.abs() * 1.05 + r.land * 4.5;
    let source = world(c, r.s, r.x, 0.10);
    for i in 0..77 {
        let j = i * 31;
        let t = (r.time * (1.75 + noise(j)) + noise(j + 1)).fract();
        let side = if i % 2 == 0 { 1. } else { -1. };
        let v = (side * noise(j + 5) - r.lean) * power;
        let pos = source
            + vec3(
                v * t * 1.63 + side * 0.39,
                noise(j + 3) * power * t * (1. - t) * 3.4 + t * 0.49,
                0.25 + t * 2.62,
            );
        let a = (0.023 + 0.077 * noise(j + 4)) * (1. + 0.52 * power - t);
        let col = if r.boost > 0. && i % 3 == 0 {
            rgb(0xffc432)
        } else {
            WHITE
        };
        g.tri(
            pos,
            pos + vec3(-a, a, 0.),
            pos + vec3(a, a * 0.5, a * 1.5),
            fade(col, 1. - t * 0.84),
        );
    }
}

pub fn flurries(v: View, t: f32, speed: f32, heavy: bool) {
    let count = if heavy { 140 } else { 74 };
    let scale = (v.h / 820.).clamp(0.64, 1.55);
    for i in 0..count {
        let k = i * 37;
        let depth = noise(k + 11);
        let rate = 0.27 + depth * 0.85;
        let x = (noise(k) * v.w - t * rate * 26. + (t * 0.53 + noise(k + 1) * 6.).sin() * 13.)
            .rem_euclid(v.w);
        let y = (noise(k + 2) * v.h + t * rate * (52. + speed * 2.7)).rem_euclid(v.h);
        let length = (1.7 + speed * 0.23) * rate * scale;
        let color = fade(WHITE, 0.17 + depth * 0.61);
        draw_line(
            x,
            y,
            x - length * 0.45,
            y + length,
            (0.7 + depth * 1.85) * scale,
            color,
        );
    }
}

pub fn sky_color(c: Course) -> Color {
    rgb([0x91bce9, 0xd08db0, 0x2064a0][c as usize])
}
