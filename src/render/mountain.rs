use super::geometry::*;
use crate::{
    course::{Course, GATE_SPACING},
    run::Run,
};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub fn world(c: Course, s: f32, x: f32, y: f32) -> Vec3 {
    vec3(c.center(s) + x, c.ground(s, x) + y, -s)
}

pub fn slope(c: Course, s: f32) -> Quat {
    rotate_x(c.grade(s).atan())
}

fn ground_vertex(c: Course, s: f32, u: f32, seed: i32) -> Vec3 {
    let x = c.width(s) * u;
    let bumps = ((u.abs() - 1.14) * 0.8).clamp(0., 1.);
    world(c, s, x, bumps * (noise(seed) - 0.5) * 3.5)
}

fn snow(g: &mut Batch, c: Course, focus: f32) {
    const X: [f32; 23] = [
        -8., -5., -3.8, -2.65, -1.95, -1.48, -1.15, -1., -0.89, -0.72, -0.4, 0., 0.4, 0.72, 0.89,
        1., 1.15, 1.48, 1.95, 2.65, 3.8, 5., 8.,
    ];
    let offset = (focus / 2.).floor() as i32 - 12;
    let mut last = [Vec3::ZERO; X.len()];
    let mut colors = [WHITE; X.len()];
    for row in offset..offset + 106 {
        let s = row as f32 * 2.;
        let mut prev = Vec3::ZERO;
        let mut prev_color = WHITE;
        let bank_light = (s * 0.044).cos();
        let mut new = [Vec3::ZERO; X.len()];
        let mut next_colors = [WHITE; X.len()];
        for (i, u) in X.iter().copied().enumerate() {
            let seed = row * 183 + i as i32 * 13;
            let p = ground_vertex(c, s, u, seed);
            let edge = ((u.abs() - 0.61) * 1.65).clamp(0., 1.);
            let side = u.signum() * (0.19 + bank_light * 0.17);
            let shadow = (0.045
                + edge * (0.44 + side + noise(seed) * 0.43)
                + noise(seed + 7) * 0.11
                + 0.035 * (s * 0.33).cos())
            .max(0.);
            let light = if c == Course::Altai {
                rgb(0xfff6e3)
            } else {
                rgb(0xfafcff)
            };
            let col = mix(light, rgb(0x7dadd9), shadow);
            if i != 0 && row != offset {
                g.gradient(
                    [last[i - 1], last[i], p, prev],
                    [colors[i - 1], colors[i], col, prev_color],
                );
            }
            prev = p;
            prev_color = col;
            new[i] = p;
            next_colors[i] = col;
        }
        last = new;
        colors = next_colors;

        if s - focus < 63. {
            // Snow ripples and wind-scoured patches, stationary in world space.
            for j in 0..10 {
                let seed = row * 438 + j * 23;
                let w = c.width(s);
                let x = w * (noise(seed) * 1.95 - 0.975);
                let a = s + noise(seed + 1) * 2.;
                let size = 0.05 + noise(seed + 2).powi(3) * 0.85;
                let p = world(c, a, x, 0.032);
                let q = world(c, a + size, x + size * 0.2, 0.035);
                let color = if j % 3 == 0 {
                    rgb(0xffffff)
                } else {
                    rgb(0xc7dff6)
                };
                g.tri(p, q, p + Vec3::X * size * 0.21, color);
            }
            for side in [-1., 1.] {
                let u = side * 0.96;
                let width = 0.045;
                let a = world(c, s, c.width(s) * u, 0.058);
                let b = world(c, s + 2., c.width(s + 2.) * u, 0.058);
                let dx = Vec3::X * width;
                g.quad(a - dx, a + dx, b + dx, b - dx, rgb(0x72aad4));
            }
        }
    }
}

/// Alternating skirts with a jagged snow cap and a dark green underskirt.
pub fn pine(g: &mut Batch, p: Vec3, h: f32, seed: i32, near: bool) {
    let wide = (0.17 + noise(seed * 17) * 0.10) * h;
    let green = mix(rgb(0x12304a), rgb(0x276064), noise(seed + 42));
    let sides: usize = if near { 12 } else { 6 };
    let levels = if near { 6 } else { 4 };
    if near || h > 6. {
        g.tube(
            p - Vec3::Y * h * 0.08,
            p + Vec3::Y * h * 0.48,
            h * 0.034,
            h * 0.014,
            rgb(0x5d4140),
        );
    }
    let density = 0.74 + noise(seed + 5) * 0.18;
    let phase = noise(seed) * TAU;
    for level in 0..levels {
        let v = level as f32 / levels as f32;
        let radius = wide * (1. - v * 0.84);
        let base = p + Vec3::Y * h * (0.095 + v * 0.82);
        let length = h * ((1. - v) * 0.27 + 0.25).min(0.905 - v * 0.82);
        let tip = base + Vec3::Y * length;
        let point = |j: usize| {
            let angle = phase + j as f32 * TAU / sides as f32 + 0.34 * level as f32;
            let (sn, cs) = angle.sin_cos();
            let size = (if j % 2 == 1 { 1.14 } else { 0.72 }) * radius;
            let jitter = noise(seed * 67 + j as i32 * 123 + level * 3);
            let bottom = base + vec3(cs * size, (jitter - 0.45) * 0.21 * radius, sn * size);
            let cap = bottom.lerp(tip, 0.06 + jitter * 0.2);
            let light = 0.6 + cs * 0.22 + sn * 0.11 + jitter * 0.12;
            (bottom, cap, light)
        };
        let mut a = point(sides - 1);
        for j in 0..sides {
            let b = point(j);
            let lit = (a.2 + b.2) * 0.5;
            let fill = shade(green, 0.55 + lit * 0.72);
            g.quad(a.0, a.1, b.1, b.0, fill);
            let cover = mix(rgb(0x4081a8), rgb(0xf4fbff), (lit - 0.35) * 1.46);
            let col = if level == levels - 1 || noise(seed + level * 23) < density {
                cover
            } else {
                shade(fill, 1.19)
            };
            g.tri(a.1, b.1, tip, col);
            a = b;
        }
    }
}

pub fn rock(g: &mut Batch, p: Vec3, size: f32) {
    g.at(
        Mat4::from_scale_rotation_translation(Vec3::splat(size), rotate_y(p.x), p),
        |g| {
            g.hull(
                Vec3::ZERO,
                &[
                    [-0.38, 1.48, 1.19, 0.],
                    [0.48, 1.34, 1.01, 0.06],
                    [1.14, 0.91, 0.75, -0.2],
                    [1.24, 0.55, 0.5, -0.21],
                ],
                7,
                rgb(0x52667b),
            );
            g.hull(
                Vec3::ZERO,
                &[
                    [0.91, 1.17, 0.9, -0.14],
                    [1.23, 0.97, 0.77, -0.2],
                    [1.36, 0.66, 0.5, -0.19],
                ],
                7,
                rgb(0xf8fcff),
            );
        },
    );
}

fn flag(g: &mut Batch, pos: Vec3, side: f32, t: f32) {
    let y = Vec3::Y;
    for i in 0..4 {
        let color = if i % 2 == 0 {
            rgb(0x1a3956)
        } else {
            rgb(0xfbf1d9)
        };
        g.block(
            pos + y * (i as f32 * 0.55 + 0.24),
            vec3(0.095, 0.555, 0.095),
            color,
        );
    }
    let up = pos + y * 2.24;
    let end = up + vec3(side * 1.08, 0.08 * (t * 6. + pos.z).sin(), 0.16);
    g.tri(up, end - y * 0.39, up - y * 0.78, rgb(0xf03920));
    let star = up + vec3(side * 0.28, -0.39, 0.063);
    g.star(star, vec3(0.18, 0., 0.025), Vec3::Y * 0.18, rgb(0xffefa6));
}

fn cabin(g: &mut Batch, p: Vec3, dir: f32) {
    g.at(transform(p, rotate_y(-dir * 0.55)), |g| {
        g.block(vec3(0., 1.3, 0.), vec3(6.4, 5.4, 5.), rgb(0xb54a2c));
        g.tri(
            vec3(-3.2, 4., 2.5),
            vec3(0., 6., 2.5),
            vec3(3.2, 4., 2.5),
            rgb(0x85432c),
        );
        for side in [-1., 1.] {
            g.at(
                transform(vec3(side * 1.86, 4.83, 0.), rotate_z(-side * 0.57)),
                |g| {
                    g.block(Vec3::ZERO, vec3(4.52, 0.32, 6.2), rgb(0x293744));
                    g.block(Vec3::Y * 0.31, vec3(4.55, 0.36, 6.18), rgb(0xf4f7ff));
                },
            );
            let x = 1.95 * side;
            g.block(vec3(x, 2.3, 2.53), vec3(1.48, 1.66, 0.16), rgb(0x4a3029));
            for dx in [-0.31, 0.31] {
                for dy in [-0.33, 0.33] {
                    g.block(
                        vec3(x + dx, 2.3 + dy, 2.63),
                        vec3(0.55, 0.58, 0.1),
                        rgb(0xffce53),
                    );
                }
            }
            g.block(vec3(x, 1.5, 2.73), vec3(1.68, 0.19, 0.4), WHITE);
        }
        g.block(vec3(0., 1.3, 2.51), vec3(1.39, 3.4, 0.15), rgb(0x3e3430));
        g.block(vec3(2., 5.55, -0.9), vec3(0.93, 2.7, 0.92), rgb(0x5e4042));
        g.block(vec3(2., 6.95, -0.9), vec3(1.2, 0.22, 1.13), rgb(0x242b35));
    });
}

fn tower(g: &mut Batch, p: Vec3, t: f32) {
    let red = rgb(0xf24b30);
    let steel = rgb(0x354655);
    let leg = |i: i32, j: i32| {
        let w = 1.85 - j as f32 * 0.33;
        p + vec3(
            if i == 0 || i == 3 { -w } else { w },
            j as f32 * 3.8,
            if i <= 1 { w } else { -w },
        )
    };
    for j in 0..5 {
        let paint = if j % 2 == 1 { WHITE } else { red };
        for i in 0..4 {
            let a = leg(i, j);
            let b = leg(i, j + 1);
            let c = leg((i + 1) % 4, j + 1);
            let d = leg((i + 1) % 4, j);
            g.tube(a, b, 0.125, 0.12, paint);
            g.tube(a, c, 0.058, 0.058, steel);
            g.tube(d, b, 0.058, 0.058, steel);
            g.tube(b, c, 0.08, 0.08, paint);
        }
    }
    g.block(p + Vec3::Y * 19.95, vec3(0.14, 2.35, 0.14), steel);
    let lamp = if (t * 4.).sin() > 0. {
        rgb(0xff9917)
    } else {
        red
    };
    g.oval(p + Vec3::Y * 21.17, Vec3::splat(0.32), lamp);
    for h in [11., 14., 17.] {
        g.block(p + vec3(0., h, 1.), vec3(2.5, 0.4, 0.3), red);
    }
}

fn fence(g: &mut Batch, c: Course, s: f32, side: f32) {
    let post = |s: f32| world(c, s, side * (c.width(s) + 0.65), 0.);
    let red = rgb(0xd93325);
    for j in 0..5 {
        let d = s + j as f32 * 4.;
        let a = post(d);
        let b = post(d + 4.);
        g.block(a + Vec3::Y * 0.67, vec3(0.14, 1.7, 0.14), rgb(0x4c3841));
        g.block(a + Vec3::Y * 1.52, vec3(0.18, 0.17, 0.18), WHITE);
        if j < 4 {
            for k in [0.6, 1.23] {
                let u = Vec3::Y * k;
                g.quad(a + u, b + u, b + u * 0.8, a + u * 0.8, red);
            }
        }
    }
}

fn forest(g: &mut Batch, c: Course, focus: f32, time: f32) {
    let offset = (focus / 4.).floor() as i32;
    for row in (offset - 3..offset + 44).rev() {
        let base_s = row as f32 * 4.;
        let near = base_s - focus < 55.;
        for side in [-1., 1.] {
            let seed = row * 113 + side as i32 * 957 + c as i32 * 155;
            let station = (row + if side > 0. { 17 } else { 0 }).rem_euclid(62);
            if station == 0 {
                let p = world(c, base_s, side * (c.width(base_s) + 5.), -0.6);
                if row.rem_euclid(124) < 62 {
                    if base_s - focus < 132. {
                        tower(g, p, time);
                    }
                } else {
                    cabin(g, p, side);
                }
            }
            if row.rem_euclid(6) == 2 {
                let x = c.width(base_s) * side;
                flag(g, world(c, base_s, x, 0.), side, time);
            }
            if station == 22 || station == 42 || station == 5 {
                fence(g, c, base_s, side);
            }
            for j in 0..3 {
                let k = seed + j * 257;
                if j > 0 && noise(k + 87) > 0.76 {
                    continue;
                }
                if j == 0 && !(3..=59).contains(&station) {
                    continue;
                }
                let s = base_s + (noise(k) - 0.5) * 3.;
                let x = side * (c.width(s) + 2.4 + j as f32 * 6.7 + noise(k + 1) * 5.5);
                let meadow = 0.62 + 0.34 * (0.5 + 0.5 * (s * 0.023 + side * 1.74).cos());
                let h = (4.6 + 7.7 * noise(k + 3) + j as f32 * 1.3) * meadow;
                let p = world(c, s, x, -0.75);
                if j == 0 && noise(k + 4) < 0.22 {
                    rock(g, p, 1.7 + 1.6 * noise(k + 12));
                } else if j > 0 || noise(k + 2) < 0.71 {
                    pine(g, p, h, k, near && j == 0);
                }
            }
            // Angular cast shadows break up the snow at the verges.
            if near && noise(seed + 23) > 0.27 {
                let s = base_s;
                let a = world(c, s, side * c.width(s) * 0.92, 0.07);
                let tip_s = s - 2.3;
                let reach = if side > 0. { 0.65 } else { 0.3 };
                let b = world(
                    c,
                    tip_s,
                    side * c.width(tip_s) * (0.91 - reach * noise(seed + 5)),
                    0.08,
                );
                let d = world(c, s - 3., side * c.width(s - 3.) * 0.92, 0.07);
                g.tri(a, b, d, fade(rgb(0x76a4d6), 0.26));
            }
        }
    }
}

// Five by seven lettering on the course gates, including the finish in Cyrillic.
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'Ф' => [4, 14, 21, 21, 21, 14, 4],
        'И' => [17, 17, 19, 21, 25, 17, 17],
        'Н' => [17, 17, 17, 31, 17, 17, 17],
        'Ш' => [21, 21, 21, 21, 21, 21, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '6' => [6, 8, 16, 30, 17, 17, 14],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        _ => [0; 7],
    }
}

fn gate(g: &mut Batch, c: Course, s: f32) {
    let finish = c.length() == s;
    let width = c.width(s);
    let red = if finish { rgb(0xf72b18) } else { rgb(0x12477a) };
    let banner = if finish {
        "ФИНИШ".to_owned()
    } else {
        format!("{} M", s as u32)
    };
    let pos = world(c, s, 0., 0.);
    g.at(Mat4::from_translation(pos), |g| {
        for side in [-1., 1.] {
            let p = vec3(side * (width + 0.2), 0., 0.);
            for j in 0..6 {
                g.block(
                    p + Vec3::Y * (j as f32 * 1.42 + 0.47),
                    vec3(0.72, 1.42, 0.77),
                    if j % 2 == 0 { WHITE } else { rgb(0xf7341f) },
                );
            }
            if finish {
                let start = Vec3::X * (side * width);
                for k in 0..16 {
                    for j in 0..2 {
                        let a = start - Vec3::X * (side * k as f32 * width / 16.)
                            + vec3(0., 0.12 + (j as f32 * 0.5) * -c.grade(s), j as f32 * 0.5);
                        let dx = Vec3::X * side * width / 16.;
                        let dz = vec3(0., -c.grade(s) * 0.5, 0.5);
                        g.quad(
                            a,
                            a - dx,
                            a - dx + dz,
                            a + dz,
                            if (k + j) % 2 == 0 { WHITE } else { BLACK },
                        );
                    }
                }
            }
        }
        g.block(vec3(0., 7., 0.), vec3(width * 2. + 1.1, 2.52, 0.52), red);
        g.block(
            vec3(0., 8.32, 0.),
            vec3(width * 2. + 1.3, 0.21, 0.62),
            WHITE,
        );
        for side in [-1., 1.] {
            g.star(
                vec3((width - 1.6) * side, 7., 0.29),
                Vec3::X,
                Vec3::Y,
                rgb(0xffcf50),
            );
        }
        let unit = 0.235;
        let start = -(banner.chars().count() as f32 * 6. - 1.) * 0.5 * unit;
        for (i, ch) in banner.chars().enumerate() {
            for (j, row) in glyph(ch).iter().enumerate() {
                for k in 0..5 {
                    if row & (16 >> k) == 0 {
                        continue;
                    }
                    let a = vec3(
                        start + (i * 6 + k) as f32 * unit,
                        7. + (2.5 - j as f32) * unit,
                        0.268,
                    );
                    let (x, y) = (Vec3::X * unit, Vec3::Y * unit);
                    g.quad(a, a + x, a + x + y, a + y, WHITE);
                }
            }
        }
    });
}

pub fn mountain(g: &mut Batch, r: &Run) {
    snow(g, r.course, r.s);
    forest(g, r.course, r.s, r.time + r.drop_time);
    for s in (GATE_SPACING..=r.course.length() as usize).step_by(GATE_SPACING) {
        if (-10.0..170.0).contains(&(s as f32 - r.s)) {
            gate(g, r.course, s as f32);
        }
    }
}

pub fn log(g: &mut Batch) {
    let trunk = rgb(0x914b31);
    let dark = rgb(0x432716);
    g.tube(
        vec3(-3.25, 0.42, 0.),
        vec3(3.25, 0.4, 0.),
        0.47,
        0.43,
        trunk,
    );
    for sign in [-1., 1.] {
        let p = vec3(sign * 3.26, 0.42, 0.);
        g.tube(p, p + Vec3::X * 0.012, 0.37, 0.37, rgb(0xd09249));
        g.tube(p + Vec3::X * 0.02, p + Vec3::X * 0.028, 0.15, 0.15, dark);
        g.tube(
            vec3(sign * 1.96, 0.38, 0.),
            vec3(sign * 2.28, 1.05, 0.27),
            0.19,
            0.11,
            trunk,
        );
    }
    g.block(vec3(0., 0.81, 0.), vec3(6.37, 0.20, 0.55), rgb(0xf2f7ff));
}

pub fn ramp(g: &mut Batch) {
    let a = vec3(-2.55, 0.06, 5.);
    let b = vec3(2.55, 0.06, 5.);
    let c = vec3(2.55, 1.17, 0.);
    let d = vec3(-2.55, 1.17, 0.);
    g.quad(a, b, c, d, rgb(0x1e4763));
    for side in [-1., 1.] {
        let near = vec3(side * 2.55, 0.05, 5.);
        let far = vec3(side * 2.55, 1.19, 0.);
        let dx = Vec3::X * side * 0.27;
        g.tri(near, far, vec3(side * 2.55, 0., 0.), rgb(0x1d2b44));
        g.quad(near, near - dx, far - dx, far, rgb(0xff4026));
    }
    for i in 0..3 {
        let z = 0.3 + i as f32 * 1.5;
        let p = |x: f32, d: f32| vec3(x, 1.215 - (z + d) * 0.222, z + d);
        for side in [-1., 1.] {
            g.quad(
                p(0., 0.),
                p(1.35 * side, 0.7),
                p(1.35 * side, 1.25),
                p(0., 0.55),
                rgb(0xffcd38),
            );
        }
    }
}

pub fn bottle(g: &mut Batch, size: f32) {
    g.at(Mat4::from_scale(Vec3::splat(size)), |g| {
        let glass = rgb(0x14d2ac);
        g.hull(
            Vec3::ZERO,
            &[
                [0., 0.19, 0.19, 0.],
                [0.06, 0.215, 0.215, 0.],
                [0.62, 0.215, 0.215, 0.],
                [0.75, 0.095, 0.095, 0.],
                [0.97, 0.095, 0.095, 0.],
            ],
            8,
            glass,
        );
        g.hull(
            Vec3::ZERO,
            &[[0.13, 0.22, 0.22, 0.], [0.57, 0.22, 0.22, 0.]],
            8,
            rgb(0xfff5d9),
        );
        g.block(vec3(0., 0.975, 0.), vec3(0.19, 0.115, 0.19), rgb(0xff3714));
        g.star(
            vec3(0., 0.35, 0.209),
            Vec3::X * 0.15,
            Vec3::Y * 0.16,
            rgb(0xef2912),
        );
        g.block(vec3(-0.13, 0.42, 0.17), vec3(0.022, 0.47, 0.016), WHITE);
    });
}

pub fn pickup(g: &mut Batch, p: Vec3, drink: bool, t: f32) {
    let bounce = (p.z + t * 4.).sin() * 0.12;
    g.at(
        transform(p + Vec3::Y * bounce, rotate_y((p.z + t * 2.3).sin() * 0.47)),
        |g| {
            if drink {
                let center = Vec3::Y * 0.3;
                for i in 0..16 {
                    let a = i as f32 * PI / 8.;
                    let point = |r: f32| center + vec3(r.cos(), r.sin(), 0.) * 1.24;
                    g.tube(point(a), point(a + PI / 8.), 0.055, 0.055, rgb(0xffca26));
                }
                g.at(Mat4::from_translation(-Vec3::Y * 0.65), |g| bottle(g, 1.85));
            } else {
                let x = Vec3::X;
                let y = Vec3::Y;
                g.star(-0.035 * Vec3::Y, x * 0.69, y * 0.69, rgb(0xba5908));
                g.star(Vec3::Z * 0.02, x * 0.62, y * 0.62, rgb(0xffcc21));
                g.star(
                    Vec3::Z * 0.045 + Vec3::Y * 0.035,
                    x * 0.35,
                    y * 0.35,
                    rgb(0xfff494),
                );
            }
        },
    );
}
