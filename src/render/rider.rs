//! Articulated rider. Poses share the same hip, shoulder, hand and weapon
//! attachment points in the helicopter, on snow and during a spin.
use super::{
    geometry::*,
    mountain::{bottle, slope, world},
};
use crate::run::{Phase, Run, BOOST_TIME, DRINK_TIME, RELOAD_TIME};
use macroquad::prelude::*;
use std::f32::consts::PI;

const COAT: u32 = 0xff3019;
const TRIM: u32 = 0xffebc2;
const BLUE: u32 = 0x183152;
const GLOVE: u32 = 0x141d28;

fn board(g: &mut Batch) {
    // Longitudinal sidecut, turned up at both ends.
    let stations = [
        (-1.16, 0.25, 0.07),
        (-1.09, 0.17, 0.19),
        (-0.92, 0.082, 0.219),
        (-0.70, 0.065, 0.218),
        (0., 0.063, 0.184),
        (0.72, 0.065, 0.218),
        (0.93, 0.088, 0.222),
        (1.10, 0.19, 0.18),
        (1.17, 0.28, 0.05),
    ];
    let depth = Vec3::Y * 0.055;
    for (i, pair) in stations.windows(2).enumerate() {
        let (x, y, z) = pair[0];
        let (xx, yy, zz) = pair[1];
        let (a, b, c, d) = (
            vec3(x, y, -z),
            vec3(x, y, z),
            vec3(xx, yy, zz),
            vec3(xx, yy, -zz),
        );
        let base = rgb(0x102033);
        g.quad(a - depth, b - depth, c - depth, d - depth, base);
        g.quad(
            a,
            b,
            c,
            d,
            if i == 1 || i == 6 {
                rgb(0xfd3923)
            } else {
                base
            },
        );
        for (v, w) in [(a, d), (b, c)] {
            g.quad(v, w, w - depth, v - depth, rgb(0xef2411));
            g.quad(
                v,
                w,
                w * vec3(1., 1., 0.91),
                v * vec3(1., 1., 0.91),
                rgb(0xffd533),
            );
        }
    }
    for side in [-1., 1.] {
        let p = vec3(0.788 * side, 0.082, 0.);
        g.star(
            p,
            vec3(0.15, 0.015 * side, 0.),
            -Vec3::Z * 0.17,
            rgb(0xffcf23),
        );
        g.block(
            vec3(0.375 * side, 0.10, 0.),
            vec3(0.268, 0.105, 0.39),
            rgb(0x992322),
        );
        g.block(
            vec3(0.375 * side, 0.219, 0.158),
            vec3(0.198, 0.23, 0.065),
            rgb(0xf34d18),
        );
    }
    g.star(Vec3::ZERO, Vec3::X * 0.22, Vec3::Z * 0.19, rgb(COAT));
}

fn leg(g: &mut Batch, foot: Vec3, hip: Vec3, knee_dir: Vec3, sign: f32, yaw: f32) {
    let knee = (foot + hip) * 0.5 + knee_dir * 0.235 + Vec3::X * sign * 0.035;
    g.tube(hip, knee, 0.17, 0.155, rgb(BLUE));
    g.tube(knee, foot + Vec3::Y * 0.088, 0.15, 0.128, rgb(0x203958));
    g.oval(knee, vec3(0.141, 0.138, 0.15), rgb(0x203958));
    g.at(transform(foot, rotate_y(yaw + 0.13 * sign)), |g| {
        g.hull(
            Vec3::ZERO,
            &[
                [-0.055, 0.131, 0.225, -0.034],
                [0.064, 0.128, 0.213, -0.04],
                [0.144, 0.122, 0.139, 0.],
                [0.216, 0.125, 0.141, 0.],
            ],
            8,
            rgb(GLOVE),
        );
        g.block(
            vec3(0., 0.084, -0.11),
            vec3(0.222, 0.045, 0.096),
            rgb(0xecc06c),
        );
        g.block(
            vec3(0., 0.16, 0.11),
            vec3(0.228, 0.054, 0.06),
            rgb(0xdd441a),
        );
    });
}

pub fn head(g: &mut Batch, soldier: bool) {
    let skin = rgb(0xe69960);
    let fur = rgb(if soldier { 0x544e41 } else { 0x322e31 });
    let hat = rgb(if soldier { 0x68704e } else { 0x4e3c35 });
    g.oval(Vec3::ZERO, vec3(0.176, 0.211, 0.182), skin);
    g.oval(
        vec3(0., -0.1, -0.052),
        vec3(0.169, 0.135, 0.16),
        rgb(0x39231b),
    );
    g.oval(vec3(0., -0.044, -0.173), vec3(0.061, 0.057, 0.071), skin);
    g.block(
        vec3(0., -0.115, -0.205),
        vec3(0.117, 0.022, 0.028),
        rgb(0xf6d0a2),
    );
    if soldier {
        for x in [-0.068, 0.068] {
            g.block(
                vec3(x, 0.02, -0.166),
                vec3(0.085, 0.024, 0.037),
                rgb(0x29201f),
            );
        }
    } else {
        // Wraparound mirrored goggles with amber sky and snowy reflections.
        g.oval(
            vec3(0., 0.034, -0.098),
            vec3(0.206, 0.106, 0.141),
            rgb(0x11192b),
        );
        g.oval(
            vec3(0., 0.038, -0.143),
            vec3(0.195, 0.083, 0.114),
            rgb(0xff9312),
        );
        for sign in [-1., 1.] {
            g.tri(
                vec3(0., 0.045, -0.265),
                vec3(sign * 0.166, 0.084, -0.204),
                vec3(sign * 0.131, 0.033, -0.241),
                rgb(0xffda53),
            );
            g.block(
                vec3(sign * 0.179, 0.036, 0.),
                vec3(0.051, 0.077, 0.199),
                rgb(0x14191e),
            );
        }
    }
    // Ushanka crown, fur ear flaps and star badge.
    g.hull(
        Vec3::Y * 0.09,
        &[
            [-0.01, 0.218, 0.197, 0.],
            [0.138, 0.243, 0.221, 0.],
            [0.19, 0.17, 0.164, 0.],
        ],
        9,
        hat,
    );
    for sign in [-1., 1.] {
        g.oval(
            vec3(sign * 0.199, 0.053, 0.03),
            vec3(0.06, 0.179, 0.137),
            fur,
        );
    }
    g.block(vec3(0., 0.183, -0.174), vec3(0.352, 0.156, 0.089), fur);
    g.star(
        vec3(0., 0.187, -0.222),
        Vec3::X * 0.087,
        Vec3::Y * 0.087,
        rgb(0xffc732),
    );
    g.star(
        vec3(0., 0.187, -0.225),
        Vec3::X * 0.064,
        Vec3::Y * 0.064,
        rgb(0xff3215),
    );
}

pub fn sleeve(g: &mut Batch, start: Vec3, elbow: Vec3, hand: Vec3, soldier: bool) {
    let color = if soldier { rgb(0x7e814b) } else { rgb(COAT) };
    g.tube(start, elbow, 0.129, 0.102, color);
    g.oval(start, vec3(0.123, 0.133, 0.117), color);
    g.oval(elbow, Vec3::splat(0.108), color);
    if !soldier {
        for u in [0.23, 0.47] {
            g.tube(
                start.lerp(elbow, u),
                start.lerp(elbow, u + 0.105),
                0.132,
                0.128,
                rgb(TRIM),
            );
        }
    }
    g.tube(elbow, hand, 0.117, 0.087, color);
    g.tube(elbow.lerp(hand, 0.77), hand, 0.101, 0.087, rgb(0x27293a));
    g.oval(hand, Vec3::splat(0.088), rgb(GLOVE));
}

/// Origin at the rear grip. Barrel runs along negative Z.
fn rifle(g: &mut Batch) {
    let black = rgb(0x182031);
    let metal = rgb(0x495361);
    let wood = rgb(0xb66220);
    let hi = rgb(0xe38731);
    g.block(vec3(0., 0.015, -0.11), vec3(0.102, 0.133, 0.48), black);
    g.block(vec3(0., 0.081, -0.115), vec3(0.076, 0.037, 0.42), metal);
    g.block(vec3(0., 0., 0.246), vec3(0.085, 0.082, 0.37), wood);
    g.block(vec3(0., -0.038, 0.394), vec3(0.095, 0.15, 0.18), wood);
    g.block(vec3(0., -0.035, 0.486), vec3(0.097, 0.16, 0.026), black);
    g.block(vec3(0., -0.098, 0.032), vec3(0.073, 0.215, 0.1), wood);
    g.block(vec3(0., 0.032, -0.502), vec3(0.096, 0.121, 0.324), wood);
    g.block(vec3(0., 0.09, -0.505), vec3(0.087, 0.026, 0.28), hi);
    g.tube(
        vec3(0., 0.015, -0.58),
        vec3(0., 0.015, -1.08),
        0.033,
        0.029,
        black,
    );
    g.tube(
        vec3(0., 0.077, -0.63),
        vec3(0., 0.067, -0.81),
        0.029,
        0.025,
        metal,
    );
    g.block(vec3(0., 0.073, -0.958), vec3(0.042, 0.148, 0.043), black);
    for j in 0..4 {
        let f = j as f32;
        g.at(
            transform(
                vec3(0., -0.082 - f * 0.076, -0.206 - f * f * 0.012),
                rotate_x(0.18 * f),
            ),
            |g| {
                g.block(Vec3::ZERO, vec3(0.079, 0.115, 0.134), black);
                for sign in [-1., 1.] {
                    g.block(vec3(sign * 0.041, 0., 0.), vec3(0.006, 0.094, 0.02), metal);
                }
            },
        );
    }
}

pub fn parka(g: &mut Batch, soldier: bool) {
    let jacket = rgb(if soldier { 0x78834f } else { COAT });
    g.hull(
        Vec3::ZERO,
        &[
            [-0.068, 0.3, 0.205, 0.02],
            [0., 0.333, 0.24, 0.01],
            [0.13, 0.295, 0.208, 0.],
            [0.38, 0.343, 0.23, -0.005],
            [0.493, 0.31, 0.209, -0.01],
            [0.568, 0.215, 0.17, -0.012],
        ],
        10,
        jacket,
    );
    if soldier {
        g.block(
            vec3(0., 0.115, 0.),
            vec3(0.566, 0.088, 0.438),
            rgb(0x403528),
        );
        g.block(
            vec3(0., 0.115, -0.233),
            vec3(0.097, 0.081, 0.042),
            rgb(0xc79c3a),
        );
        for sign in [-1., 1.] {
            g.block(
                vec3(0.193 * sign, 0.5, 0.),
                vec3(0.117, 0.044, 0.32),
                rgb(0xb82e1c),
            );
            g.block(
                vec3(0.18 * sign, 0.32, -0.204),
                vec3(0.166, 0.14, 0.062),
                rgb(0x58613c),
            );
        }
    } else {
        // The rear race insignia is visible throughout a descent.
        g.hull(
            Vec3::ZERO,
            &[[-0.04, 0.335, 0.242, 0.015], [0.01, 0.344, 0.241, 0.015]],
            10,
            rgb(0x951728),
        );
        g.block(
            vec3(0., 0.238, -0.218),
            vec3(0.023, 0.536, 0.037),
            rgb(0x981122),
        );
        g.star(
            vec3(0., 0.228, 0.242),
            Vec3::X * 0.192,
            Vec3::Y * 0.189,
            rgb(TRIM),
        );
        for s in [-1., 1.] {
            for y in [0.19, 0.257] {
                let p = vec3(0.144 * s, y, 0.203);
                let edge = vec3(0.277 * s, y + 0.025, 0.132);
                g.quad(
                    p,
                    edge,
                    edge + Vec3::Y * 0.037,
                    p + Vec3::Y * 0.037,
                    rgb(TRIM),
                );
            }
        }
        g.oval(
            vec3(0., 0.464, 0.124),
            vec3(0.292, 0.122, 0.159),
            rgb(0xcc1f18),
        );
        g.oval(
            vec3(0., 0.523, 0.115),
            vec3(0.276, 0.091, 0.153),
            rgb(0xfe3b1b),
        );
    }
}

struct Pose {
    board_yaw: f32,
    bend: f32,
    turn: f32,
    look: f32,
    aim: f32,
    drink: f32,
    recoil: f32,
    reload: f32,
}

fn model(g: &mut Batch, pose: Pose) -> Vec3 {
    let Pose {
        board_yaw,
        bend,
        turn,
        look,
        aim,
        drink,
        recoil,
        reload,
    } = pose;
    let board_rot = rotate_y(board_yaw);
    let tilt = rotate_z(-turn * 0.49) * rotate_x(-0.20 - bend * 0.35) * rotate_y(look);
    let waist = vec3(turn * 0.177, 0.786 - bend * 0.19, 0.015 + 0.08 * bend);
    let mut muzzle = Vec3::ZERO;
    g.at(transform(Vec3::ZERO, board_rot), board);
    for sign in [-1., 1.] {
        let foot = board_rot * vec3(sign * 0.375, 0.175, 0.);
        let hip = waist + tilt * vec3(0.13 * sign, -0.008, 0.);
        let knee_dir = rotate_y(board_yaw - sign * 0.19) * Vec3::NEG_Z;
        leg(g, foot, hip, knee_dir, sign, board_yaw);
    }
    g.at(transform(waist, tilt), |g| {
        parka(g, false);
        let head_pos = vec3(0., 0.709, -0.087);
        // Raised fleece collar at the back of the neck.
        g.oval(
            vec3(0., 0.655, 0.011),
            vec3(0.177, 0.10, 0.144),
            rgb(0x271f21),
        );
        // Turn to the free hand and tip the head back. Both the bottle's lip
        // and the glove follow the same mouth anchor, even during a spin.
        let head_rot = rotate_x(0.2 + bend * 0.32)
            * rotate_y(-look * 0.76 * (1. - drink) + drink * 1.19)
            * rotate_x(drink * 0.64);
        g.at(transform(head_pos, head_rot), |g| head(g, false));
        let gun_rot = rotate_y(aim - look)
            * rotate_x(-0.19 + recoil * 0.12 + 0.5 * bend + 0.32 - reload * 0.61);
        let grip = vec3(
            0.385,
            0.32 - 0.18 * drink - 0.12 * reload,
            -0.23 + 0.088 * recoil,
        );
        g.at(
            transform(grip, gun_rot * rotate_z(0.13 + reload * 0.58)),
            |g| {
                rifle(g);
                muzzle = g.pose.transform_point3(vec3(0., 0.017, -1.08));
            },
        );
        sleeve(
            g,
            vec3(0.274, 0.415, 0.),
            vec3(0.506, 0.19, 0.075),
            grip,
            false,
        );
        let start = vec3(-0.283, 0.431, 0.);
        let rest = vec3(-0.555 - 0.14 * bend, 0.257, -0.202);
        let mouth = head_pos + head_rot * vec3(0., -0.114, -0.221);
        let bottle_rot = Quat::IDENTITY.slerp(head_rot * rotate_x(PI * 0.5), drink);
        let hand = rest.lerp(mouth - bottle_rot * Vec3::Y * 0.329, drink);
        sleeve(
            g,
            start,
            vec3(-0.453 - 0.18 * drink, 0.215 + 0.291 * drink, -0.072),
            hand,
            false,
        );
        if drink > 0. {
            let rot = bottle_rot * rotate_y(-1.15 * drink);
            g.at(transform(hand - rot * Vec3::Y * 0.185, rot), |g| {
                bottle(g, 0.52)
            });
        }
    });
    muzzle
}

pub fn thrown(g: &mut Batch, pose: Mat4, bend: f32) {
    g.at(pose, |g| {
        model(
            g,
            Pose {
                board_yaw: 0.,
                bend,
                turn: 0.,
                look: 0.,
                aim: -1.12,
                drink: 0.,
                recoil: 0.,
                reload: 0.,
            },
        );
    });
}

pub fn rider(g: &mut Batch, r: &Run) -> Vec3 {
    let s = r.s;
    let x = r.x;
    let flight = &r.flight;
    let jump = (PI * flight.progress()).sin();
    let c = r.course;
    let air = flight.height + r.ramp_rise;
    let crash = if r.phase == Phase::Crashed {
        (r.end_time * 3.).min(1.)
    } else {
        0.
    };
    let twist = r.lean;
    let travel = -c.heading(s).atan();
    let board_yaw = 0.75 + twist * 0.73;
    let up_ramp = 0.22 * (r.ramp_rise * 4.).min(1.);
    let motion = slope(c, s) * rotate_x(up_ramp) * rotate_y(travel);
    let flip = rotate_x(flight.flip_angle());
    let tilt = motion
        * flip
        * rotate_y(flight.angle)
        * rotate_x(jump * 0.22)
        * rotate_z(jump * 0.30 - twist * 0.13 + crash * 1.58);
    let land = (r.land * 11.).sin().abs();
    let hurt = ((r.hurt - 1.45) * 7.86).clamp(0., PI).sin();
    let drinking = if r.drinking() {
        (((BOOST_TIME - r.boost) * PI / DRINK_TIME).sin() * 1.55).clamp(0., 1.)
    } else {
        0.
    };
    let pose = Pose {
        board_yaw,
        turn: twist + hurt * 0.51,
        look: 0.25 - 0.17 * twist,
        aim: if let Some(id) = r.target {
            let obj = &r.objects[id];
            -((obj.x - x) / (obj.s - r.s).max(1.)).atan() - 0.20
        } else if r.cooldown > 0. {
            -0.32
        } else {
            -0.96
        },
        bend: (0.16
            + 0.42 * r.tuck
            + land * 0.62
            + jump * 0.75
            + hurt * 0.68
            + 0.031 * (s * 0.72).sin())
        .clamp(-0.1, 1.1),
        drink: drinking,
        recoil: r.recoil(),
        reload: (r.reload / RELOAD_TIME * PI).sin(),
    };
    let mut muzzle = Vec3::ZERO;
    // Pitch about the rider's centre of mass, so the board arcs overhead.
    let pivot = Vec3::Y * 0.76;
    let pos = world(c, s, x, 0.043 + air + 0.077 * twist.abs() + crash * 0.21)
        + motion * (pivot - flip * pivot);
    g.at(
        transform(
            world(c, s, x, 0.044),
            slope(c, s) * rotate_y(travel + board_yaw),
        ),
        |g| {
            g.shadow(
                vec3(-0.12, 0., 0.081),
                1.18 + air * 0.05,
                0.31 + air * 0.03,
                0.46 - air * 0.054,
            );
        },
    );
    g.flash = if r.hurt > 0. && (r.hurt * 25.).sin() > 0. && crash == 0. {
        0.28
    } else {
        0.
    };
    g.at(transform(pos, tilt), |g| {
        muzzle = model(g, pose);
    });
    g.flash = 0.;
    muzzle
}
