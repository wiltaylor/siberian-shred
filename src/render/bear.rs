use super::{
    geometry::*,
    mountain::{slope, world},
};
use crate::{course::Object, run::Run};
use macroquad::prelude::*;

fn paw(g: &mut Batch, hip: Vec3, phase: f32, front: bool, fur: Color) {
    let lift = phase.sin().max(0.);
    let swing = phase.cos() * 0.335;
    let foot = vec3(hip.x * 1.12, 0.155 + lift * 0.34, hip.z + swing);
    let knee = hip.lerp(foot, 0.53) + vec3(0., 0., if front { -0.125 } else { 0.17 });
    g.tube(hip, knee, 0.33, 0.238, fur);
    g.tube(knee, foot, 0.244, 0.18, shade(fur, 0.8));
    g.oval(foot, vec3(0.225, 0.17, 0.33), rgb(0x482b27));
    if front {
        for i in -1..=1 {
            let p = foot + vec3(i as f32 * 0.097, 0.08, 0.255);
            g.tube(p, p + vec3(0., -0.11, 0.135), 0.048, 0.009, rgb(0xd6bda1));
        }
    }
}

fn face(g: &mut Batch, open: f32, fur: Color) {
    let dark = rgb(0x311d1c);
    let cream = rgb(0xffedc7);
    g.oval(Vec3::ZERO, vec3(0.605, 0.52, 0.49), fur);
    for sign in [-1., 1.] {
        let ear = vec3(sign * 0.397, 0.403, -0.066);
        g.oval(ear, vec3(0.177, 0.189, 0.137), fur);
        g.oval(ear + Vec3::Z * 0.076, vec3(0.113, 0.126, 0.087), dark);
        let eye = vec3(0.265 * sign, 0.144, 0.394);
        g.oval(eye, vec3(0.107, 0.083, 0.065), dark);
        g.oval(
            eye + Vec3::Z * 0.05,
            vec3(0.061, 0.047, 0.03),
            rgb(0xff9910),
        );
        g.oval(
            eye + vec3(-sign * 0.008, 0., 0.084),
            vec3(0.023, 0.048, 0.016),
            BLACK,
        );
        g.tube(
            eye + vec3(-0.153 * sign, 0.031, 0.046),
            eye + vec3(0.138 * sign, 0.135, -0.005),
            0.069,
            0.097,
            shade(fur, 0.67),
        );
    }
    let y = -0.284 - open * 0.113;
    g.oval(
        vec3(0., y, 0.342),
        vec3(0.327, 0.221, 0.272),
        shade(fur, 0.69),
    );
    g.oval(
        vec3(0., -0.247, 0.528),
        vec3(0.295, 0.175 + open * 0.117, 0.131),
        dark,
    );
    g.oval(
        vec3(0., y - 0.012, 0.585),
        vec3(0.181, 0.061, 0.106),
        rgb(0xd2434c),
    );
    for side in [-1., 1.] {
        let tooth = vec3(0.192 * side, -0.138, 0.687);
        g.tube(
            tooth,
            tooth - Vec3::Y * (0.13 + open * 0.054),
            0.061,
            0.008,
            cream,
        );
        let lower = vec3(0.15 * side, y - 0.087, 0.642);
        g.tube(lower, lower + Vec3::Y * 0.099, 0.05, 0.005, cream);
        g.oval(
            vec3(0.129 * side, -0.023, 0.48),
            vec3(0.194, 0.168, 0.237),
            rgb(0xd79859),
        );
    }
    g.oval(
        vec3(0., 0.044, 0.69),
        vec3(0.183, 0.123, 0.099),
        rgb(0x211f21),
    );
    g.oval(
        vec3(-0.043, 0.092, 0.768),
        vec3(0.054, 0.025, 0.018),
        rgb(0x886d5e),
    );
}

pub fn bear(g: &mut Batch, r: &Run, obj: &Object) {
    let c = r.course;
    let p = world(c, obj.s, obj.x, 0.);
    let step = if obj.active {
        r.time * 14. + obj.s * 0.13
    } else {
        0.
    };
    let bob = 0.105 * (step * 2.).sin();
    let fur = rgb(0x98522a);
    let fall = if obj.hp == 0 {
        1. - obj.flash / 0.48
    } else {
        0.
    };
    let yaw = -c.heading(obj.s).atan() + obj.velocity * 0.052;
    let roll = fall * 3.6 + 0.048 * step.sin();
    g.at(transform(p + Vec3::Y * 0.07, slope(c, obj.s)), |g| {
        g.shadow(Vec3::ZERO, 1.37, 1.44, 0.44 * (1. - fall));
    });
    g.flash = if obj.hp == 0 {
        (obj.flash - 0.39).max(0.) * 8.
    } else {
        obj.flash * 6.
    };
    let size = (1. - fall * fall)
        * (if c == crate::course::Course::Ural {
            1.14
        } else {
            1.
        });
    let position = p + vec3(fall * 1.6, fall * 1.5, 0.);
    g.at(
        Mat4::from_scale_rotation_translation(
            Vec3::splat(size),
            rotate_y(yaw) * rotate_z(roll),
            position,
        ),
        |g| {
            g.oval(
                vec3(0., 1.06 + bob, -0.32),
                vec3(0.736, 0.74, 1.04),
                shade(fur, 0.93),
            );
            g.oval(vec3(0., 1.31 + bob, 0.239), vec3(0.891, 0.817, 0.795), fur);
            for side in [-1., 1.] {
                let cycle = if side < 0. {
                    step
                } else {
                    step + std::f32::consts::PI
                };
                paw(
                    g,
                    vec3(side * 0.46, 1.04 + bob, -0.81),
                    cycle + 0.86,
                    false,
                    fur,
                );
                paw(g, vec3(side * 0.553, 1.163 + bob, 0.525), cycle, true, fur);
                // Rough points of a winter ruff.
                for j in 0..4 {
                    let p = vec3(
                        side * (0.54 + j as f32 * 0.041),
                        1.75 + bob - 0.158 * j as f32,
                        0.587,
                    );
                    g.tube(
                        p,
                        p + vec3(side * 0.18, -0.261, -0.082),
                        0.157,
                        0.003,
                        shade(fur, 1. - 0.09 * j as f32),
                    );
                }
            }
            g.at(
                transform(
                    vec3(0., 1.472 + bob, 0.95),
                    rotate_x(-0.14 + 0.05 * step.sin()),
                ),
                |g| face(g, 0.62 + 0.37 * (step * 0.34).sin(), fur),
            );
        },
    );
    g.flash = 0.;
}
