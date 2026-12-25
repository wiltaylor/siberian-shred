//! One continuous shot, from the helicopter door to the downhill camera.
use super::{
    geometry::*,
    mountain::{slope, world},
    rider,
};
use crate::run::{Run, DROP_TIME};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub fn ease(a: f32, b: f32, t: f32) -> f32 {
    let f = ((t - a) / (b - a)).clamp(0., 1.);
    f * f * (3. - 2. * f)
}

fn soldier(g: &mut Batch, side: f32, push: f32, ready: f32) {
    let p = vec3(side * 1.04, 0.016, 1.813);
    let rot = rotate_y(PI - side * 0.58);
    g.at(transform(p, rot), |g| {
        let hip = vec3(0., 0.903 - 0.135 * ready, 0.078 * ready);
        for sign in [-1., 1.] {
            let foot = vec3(sign * 0.217, 0.14, sign * side * 0.185);
            g.tube(
                hip + Vec3::X * sign * 0.112,
                foot,
                0.154,
                0.114,
                rgb(0x59603a),
            );
            g.block(foot, vec3(0.19, 0.246, 0.295), rgb(0x211f20));
        }
        g.at(
            transform(hip, rotate_x(-0.09 + 0.20 * ready - 0.405 * push)),
            |g| {
                rider::parka(g, true);
                g.at(
                    transform(vec3(0., 0.746, -0.015), rotate_x(-0.09 + push * 0.56)),
                    |g| rider::head(g, true),
                );
                for sign in [-1., 1.] {
                    let shoulder = vec3(sign * 0.287, 0.41, 0.);
                    let elbow = shoulder
                        + vec3(
                            sign * (0.096 - push * 0.04),
                            -0.235 + push * 0.239,
                            -0.188 - 0.136 * push,
                        );
                    let hand = vec3(
                        sign * 0.18 + side * 0.116,
                        0.33 + 0.107 * push,
                        -0.457 - 0.28 * push,
                    );
                    rider::sleeve(g, shoulder, elbow, hand, true);
                }
            },
        );
    });
}

fn rotors(g: &mut Batch, t: f32) {
    let steel = rgb(0x31353a);
    let black = rgb(0x111821);
    let yellow = rgb(0xffc135);
    g.tube(vec3(0., 3.24, 0.), vec3(0., 4.42, 0.), 0.19, 0.17, steel);
    g.tube(vec3(0., 4.29, 0.), vec3(0., 4.5, 0.), 0.49, 0.43, black);
    for i in 0..5 {
        g.at(
            transform(vec3(0., 4.43, 0.), rotate_y(t * 21. + i as f32 * TAU / 5.)),
            |g| {
                g.block(vec3(5.17, 0., 0.), vec3(10.34, 0.055, 0.26), steel);
                g.block(vec3(10.33, 0., 0.), vec3(0.56, 0.056, 0.263), yellow);
                g.tri(
                    vec3(0., 0., 0.),
                    vec3(10.38, 0., -0.13),
                    vec3(9.88, 0., -2.68),
                    fade(black, 0.17),
                );
            },
        );
    }
    g.at(transform(vec3(9.42, 3.56, 0.31), rotate_z(t * 29.)), |g| {
        for i in 0..3 {
            g.at(Mat4::from_rotation_z(i as f32 * TAU / 3.), |g| {
                g.block(vec3(0.855, 0., 0.), vec3(1.76, 0.156, 0.066), black);
                g.block(vec3(1.66, 0., 0.), vec3(0.30, 0.157, 0.067), yellow);
            });
        }
        g.oval(Vec3::Z * 0.05, Vec3::splat(0.215), steel);
    });
}

fn fuselage(g: &mut Batch, t: f32) {
    let olive = rgb(0x7a804d);
    let dark = rgb(0x414c33);
    let steel = rgb(0x303942);
    let glass = rgb(0x82cce0);
    let black = rgb(0x101922);
    // Rounded nose and long tapered tail, horizontal hull stations.
    g.at(transform(vec3(0., 1.18, 0.), rotate_z(PI * 0.5)), |g| {
        g.hull(
            Vec3::ZERO,
            &[
                [-3.62, 1.01, 1.045, 0.],
                [-2.15, 1.6, 1.48, 0.],
                [2.6, 1.75, 1.48, 0.],
                [3.98, 1.56, 1.36, 0.],
                [4.81, 1.11, 1.0, 0.],
                [5.21, 0.554, 0.56, 0.],
            ],
            12,
            olive,
        );
    });
    g.tube(
        vec3(2.53, 1.42, 0.),
        vec3(9.28, 2.43, 0.),
        0.94,
        0.231,
        dark,
    );
    g.tube(
        vec3(8.45, 2.01, 0.),
        vec3(9.48, 3.76, 0.),
        0.425,
        0.21,
        olive,
    );
    g.tube(
        vec3(7.89, 2.105, -1.81),
        vec3(7.89, 2.105, 1.81),
        0.123,
        0.123,
        steel,
    );
    for sign in [-1., 1.] {
        let z = sign * 0.78;
        g.tube(
            vec3(-2.64, 2.943, z),
            vec3(1.98, 2.93, z * 0.83),
            0.56,
            0.51,
            dark,
        );
        g.tube(
            vec3(-2.65, 2.943, z),
            vec3(-2.71, 2.943, z),
            0.403,
            0.403,
            black,
        );
        g.tube(
            vec3(-2.751, 2.943, z),
            vec3(-2.78, 2.943, z),
            0.17,
            0.17,
            steel,
        );
        g.tube(
            vec3(-1.04, 3., z),
            vec3(0.13, 3.47, z * 0.6),
            0.484,
            0.42,
            olive,
        );
        let wheel = vec3(1.37, -1.03, 1.554 * sign);
        for x in [0.34, 2.16] {
            g.tube(vec3(x, 0., 0.85 * sign), wheel, 0.086, 0.077, steel);
        }
        g.tube(wheel, wheel + Vec3::Z * sign * 0.264, 0.362, 0.362, black);
        g.tube(
            wheel + Vec3::Z * sign * 0.265,
            wheel + Vec3::Z * sign * 0.29,
            0.159,
            0.159,
            olive,
        );
    }
    g.tube(
        vec3(-3.7, 0.03, 0.),
        vec3(-3.76, -1., 0.),
        0.082,
        0.082,
        steel,
    );
    g.tube(
        vec3(-3.76, -1., -0.19),
        vec3(-3.76, -1., 0.19),
        0.298,
        0.298,
        black,
    );
    let a = vec3(-5.26, 1.46, 0.36);
    let b = vec3(-4.26, 2.59, 0.95);
    let c = vec3(-3.44, 2.58, 1.334);
    let d = vec3(-3.55, 1.19, 1.512);
    g.quad(a, b, c, d, black);
    g.quad(
        a.lerp(d, 0.07),
        b.lerp(d, 0.065),
        c.lerp(a, 0.055),
        d.lerp(b, 0.091),
        glass,
    );
    g.tube(
        vec3(-4.5, 1.31, 0.935),
        vec3(-3.98, 2.59, 1.069),
        0.058,
        0.058,
        steel,
    );
    g.block(vec3(-2.879, 1.92, 1.413), vec3(0.94, 1.31, 0.088), black);
    g.block(vec3(-2.879, 1.906, 1.476), vec3(0.81, 1.187, 0.04), glass);
    for x in [-1.961, 1.904, 2.648] {
        let z = if x > 2. { 1.359 } else { 1.464 };
        let p = vec3(x, 1.496, z);
        g.tube(p, p + Vec3::Z * 0.037, 0.369, 0.37, steel);
        g.tube(
            p + Vec3::Z * 0.039,
            p + Vec3::Z * 0.067,
            0.298,
            0.298,
            rgb(0x4f8596),
        );
    }
    for x in [-2.04, 2.236] {
        let p = vec3(x, 0.553, 1.462);
        g.star(p, Vec3::X * 0.442, Vec3::Y * 0.442, WHITE);
        g.star(
            p + Vec3::Z * 0.01,
            Vec3::X * 0.381,
            Vec3::Y * 0.381,
            rgb(0xfc2015),
        );
    }
    g.block(vec3(0., 1.06, 1.44), vec3(3.16, 2.28, 0.168), dark);
    g.block(
        vec3(0., 1.076, 1.55),
        vec3(2.968, 2.073, 0.10),
        rgb(0x10191b),
    );
    g.block(vec3(0., -0.094, 1.684), vec3(3.15, 0.172, 0.967), steel);
    for j in -7..8 {
        let p = vec3(j as f32 * 0.204, -0.167, 2.17);
        let dx = Vec3::X * 0.093;
        let dy = vec3(0.109, 0.139, 0.);
        g.quad(p, p + dx, p + dx + dy, p + dy, rgb(0xfac028));
    }
    // Two crew members wind up, then shove the rider through the doorway.
    let ready = ease(0.61, 1.16, t) * (1. - ease(1.18, 1.46, t));
    let push = ease(1.19, 1.51, t) * (1. - ease(1.75, 2.29, t));
    for side in [-1., 1.] {
        soldier(g, side, push, ready);
    }
    rotors(g, t);
}

pub struct DropShot {
    pub helicopter: Mat4,
    pub boarder: Mat4,
    pub crouch: f32,
    pub camera: Camera3D,
}

impl DropShot {
    pub fn new(r: &Run, chase: &Camera3D, aspect: f32) -> Self {
        let c = r.course;
        let t = r.drop_time;
        let q = ((t - 1.37) / (DROP_TIME - 1.37)).clamp(0., 1.);
        let windup = ease(0.7, 1.13, t) * (1. - ease(1.16, 1.45, t));
        let fall = ease(1.34, 3.75, t);
        let rise = ease(1.61, 3.5, t);
        let departure = vec3(5.7 * rise, 6.5 * rise, -7.5 * rise);
        let base = world(c, 0., 0., 0.);
        let sway = (t * 3.12).sin() * 0.084;
        let door = base + vec3(0., 11.8 + sway, -6.5);
        let helicopter = transform(
            door + departure,
            rotate_z(-0.11 * rise + sway * 0.09) * rotate_y(-0.54 * rise),
        );
        let position = base
            + vec3(
                0.42 * (PI * q).sin(),
                (11.81 + sway) * (1. - q * q) + q * (1. - q) * 3.,
                -4.4 * (1. - q) - windup * 0.16,
            );
        let pitch = ease(1.45, 3.48, t) * TAU;
        let rot = Quat::IDENTITY.slerp(slope(c, 0.), fall)
            * rotate_y(PI * (1. - fall) - c.heading(0.).atan() * fall)
            * rotate_x(pitch)
            * rotate_z(0.53 * (fall * PI).sin());
        // Rotate around the rider's centre of mass, not around the board.
        let pivot = Vec3::Y * 0.81;
        let boarder = transform(position + pivot - rot * pivot, rot);
        let close = ease(0., 1.05, t);
        let distance = (12.4 - 7.91 * close) * (1. + (1. - aspect).max(0.) * 0.91);
        let focus = position + Vec3::Y * (0.958 + 0.61 * (1. - close));
        let camera_pos = focus
            + vec3(
                2.3 * (1. - close) - q * 0.5,
                0.48 - 0.334 * close + q * 2.67,
                distance,
            );
        let chase_mix = ease(2.62, DROP_TIME, t);
        let follow = position - base;
        let camera = Camera3D {
            position: camera_pos.lerp(chase.position + follow, chase_mix),
            target: focus.lerp(chase.target + follow, chase_mix),
            fovy: (1. - chase_mix) * 48f32.to_radians() + chase_mix * chase.fovy,
            up: Vec3::Y,
            z_near: 0.09,
            z_far: 320.,
            ..Default::default()
        };
        Self {
            helicopter,
            boarder,
            crouch: 0.22 + 0.58 * windup + 0.67 * (PI * q).sin(),
            camera,
        }
    }

    pub fn draw(&self, g: &mut Batch, r: &Run) {
        g.at(self.helicopter, |g| fuselage(g, r.drop_time));
        rider::thrown(g, self.boarder, self.crouch);
    }
}
