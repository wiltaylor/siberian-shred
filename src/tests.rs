use crate::{
    course::{Course, Kind, Object},
    run::{Controls, Phase, Run, BOOST_TIME, CAPACITY, DROP_TIME, HEALTH, MAG_SIZE, STEP},
};
use std::f32::consts::TAU;

fn riding() -> Run {
    let mut r = Run::new(Course::Sayan);
    r.start_riding();
    r.objects.clear();
    r
}

fn advance(r: &mut Run, seconds: f32, mut input: Controls) {
    for _ in 0..(seconds / STEP).round() as usize {
        r.step(input);
        input.clear_edges();
    }
}

#[test]
fn all_courses_open_with_a_drop() {
    for c in Course::ALL {
        let mut r = Run::new(c);
        advance(
            &mut r,
            DROP_TIME - 0.05,
            Controls {
                fire: true,
                drink: true,
                ..Default::default()
            },
        );
        assert_eq!(r.phase, Phase::Drop);
        assert_eq!(r.s, 0.);
        assert_eq!(r.ammo, MAG_SIZE);
        assert_eq!(r.drinks, 2);
        advance(&mut r, 0.12, Controls::default());
        assert_eq!(r.phase, Phase::Ride);
        assert!(r.s > 0.);
        assert_eq!(c.next(1).next(-1), c);
    }
}

#[test]
fn steering_carves_and_slows_at_banks() {
    let (mut center, mut side) = (riding(), riding());
    advance(
        &mut side,
        2.,
        Controls {
            steer: 1.,
            ..Default::default()
        },
    );
    advance(&mut center, 2., Controls::default());
    assert!(side.x > 8.);
    assert!(side.x <= side.course.width(side.s) + 0.46);
    assert!(side.s < center.s);
    let before = side.x;
    advance(
        &mut side,
        0.5,
        Controls {
            steer: -1.,
            ..Default::default()
        },
    );
    assert!(side.x < before - 2.);
    assert!(side.lean < 0.);
}

#[test]
fn firing_locks_nearest_bear_then_switches_targets() {
    let mut r = riding();
    r.objects = vec![
        Object::new(Kind::Bear, 0., 23.),
        Object::new(Kind::Bear, 2., 13.),
    ];
    let fire = Controls {
        fire: true,
        ..Default::default()
    };
    r.step(fire);
    assert_eq!(r.objects[1].hp, 2);
    assert_eq!(r.objects[0].hp, 3);
    advance(&mut r, 0.67, fire);
    assert_eq!(r.bears, 2);
    assert_eq!(r.ammo, MAG_SIZE - 6);
    assert_eq!(r.health, HEALTH);
    assert!(r.score >= 500);
}

#[test]
fn gun_reloads_on_command_or_when_empty() {
    let mut r = riding();
    let fire = Controls {
        fire: true,
        ..Default::default()
    };
    r.step(fire);
    r.step(Controls {
        reload: true,
        ..Default::default()
    });
    advance(&mut r, 0.5, fire);
    assert!(r.reload > 0.);
    assert_eq!(r.ammo, MAG_SIZE - 1);
    advance(&mut r, 1., Controls::default());
    assert_eq!(r.ammo, MAG_SIZE);
    advance(&mut r, 3.69, fire);
    assert_eq!(r.ammo, 0);
    assert!(r.reload > 0.);
    advance(&mut r, 1.4, Controls::default());
    assert_eq!(r.ammo, MAG_SIZE);
}

#[test]
fn drinking_has_a_cost_and_allows_a_bear_collision() {
    let mut r = riding();
    r.objects = vec![
        Object::new(Kind::Bear, 0., 6.),
        Object::new(Kind::Rock, 0., 17.),
    ];
    let drink = Controls {
        drink: true,
        fire: true,
        ..Default::default()
    };
    advance(&mut r, 0.6, drink);
    assert_eq!(r.health, HEALTH);
    assert_eq!(r.bears, 1);
    assert_eq!(r.ammo, MAG_SIZE);
    assert_eq!(r.drinks, 1);
    advance(&mut r, 1., drink);
    assert_eq!(r.health, HEALTH);
    assert!(r.ammo < MAG_SIZE);
    assert_eq!(r.drinks, 1);
    assert!(r.speed > 23.);
    advance(&mut r, BOOST_TIME, Controls::default());
    assert_eq!(r.boost, 0.);
    for _ in 0..4 {
        r.objects.push(Object::new(Kind::Bottle, r.x, r.s + 0.01));
    }
    r.step(Controls::default());
    assert_eq!(r.drinks, CAPACITY);
}

#[test]
fn airborne_spin_clears_a_log_and_lands_with_the_board_level() {
    let mut r = riding();
    r.land = 0.;
    r.objects = vec![Object::new(Kind::Log, 0., 9.)];
    let spin = Controls {
        jump: true,
        spin: true,
        ..Default::default()
    };
    advance(&mut r, 0.5, spin);
    assert!(r.flight.height > 2.);
    advance(&mut r, 0.6, Controls::default());
    assert!(!r.flight.airborne());
    assert_eq!(r.health, HEALTH);
    assert_eq!(r.best_spin, 360);
    assert_eq!(r.flight.angle, 0.);
    assert!(r.score >= 150);
}

#[test]
fn holding_spin_off_a_ramp_can_land_a_1080() {
    let mut r = riding();
    r.objects = vec![
        Object::new(Kind::Ramp, 0., 1.),
        Object::new(Kind::Log, 0., 17.),
    ];
    let spin = Controls {
        spin: true,
        ..Default::default()
    };
    advance(&mut r, 1.17, spin);
    assert!(r.flight.angle > 2. * TAU);
    advance(&mut r, 0.7, spin);
    assert_eq!(r.best_spin, 1080);
    assert_eq!(r.health, HEALTH);
    assert!(r.score >= 1350);
}

#[test]
fn flips_combine_with_spins_and_rotate_in_opposite_directions() {
    for pace in [-1., 1.] {
        let mut r = riding();
        r.objects.push(Object::new(Kind::Ramp, 0., 0.1));
        let controls = Controls {
            pace,
            spin: true,
            ..Default::default()
        };
        advance(&mut r, 0.78, controls);
        assert!(r.flight.flip_angle() * pace < -2.8);
        advance(
            &mut r,
            1.,
            Controls {
                spin: true,
                ..Default::default()
            },
        );
        assert_eq!(r.best_spin, 1080);
        assert_eq!(r.flight.flip_angle(), 0.);
        let label = if pace > 0. { "FRONT" } else { "BACK" };
        assert_eq!(r.message, format!("{label} FLIP 1080°   +1750"));
    }
}

#[test]
fn flat_or_late_jumps_do_not_flip() {
    let mut r = riding();
    r.land = 0.;
    let jump = Controls {
        jump: true,
        pace: 1.,
        ..Default::default()
    };
    advance(&mut r, 0.35, jump);
    assert!(r.flight.airborne());
    assert_eq!(r.flight.flip_angle(), 0.);
    let mut r = riding();
    r.objects.push(Object::new(Kind::Ramp, 0., 0.1));
    advance(&mut r, 0.55, Controls::default());
    advance(&mut r, 0.35, jump);
    assert!(r.flight.ramp);
    assert_eq!(r.flight.flip_angle(), 0.);
}

#[test]
fn clustered_collisions_do_not_stack_and_break_a_streak() {
    let mut r = riding();
    r.streak = 14;
    for kind in [Kind::Rock, Kind::Pine, Kind::Log, Kind::Bear] {
        r.objects.push(Object::new(kind, 0., 1.));
    }
    advance(&mut r, 0.3, Controls::default());
    assert_eq!(r.health, HEALTH - 1);
    assert_eq!(r.multiplier(), 1);
    for _ in 0..HEALTH - 1 {
        advance(&mut r, 2., Controls::default());
        r.objects.push(Object::new(Kind::Rock, r.x, r.s + 0.61));
        r.step(Controls::default());
    }
    assert_eq!(r.phase, Phase::Crashed);
    let pos = r.s;
    advance(&mut r, 1., Controls::default());
    assert_eq!(pos, r.s);
}

#[test]
fn gates_heal_once_reward_full_health_and_exclude_the_finish() {
    let mut r = riding();
    r.health -= 2;
    r.s = 599.99;
    advance(&mut r, 0.2, Controls::default());
    assert_eq!(r.health, HEALTH - 1);
    assert_eq!(r.message, "GATE   +1 HEART");
    r.health = HEALTH;
    r.s = 1199.99;
    let score = r.score;
    r.step(Controls::default());
    assert!((500..=501).contains(&(r.score - score)));
    assert_eq!(r.health, HEALTH);
    assert_eq!(r.message, "GATE   +500");
    r.s = r.course.length() - 0.01;
    r.health -= 1;
    r.step(Controls::default());
    assert_eq!(r.phase, Phase::Finished);
    assert_eq!(r.health, HEALTH - 1);
}

#[test]
fn riding_the_boundary_or_firing_alone_cannot_win() {
    for course in Course::ALL {
        for steer in [-1., 0., 1.] {
            let mut r = Run::new(course);
            advance(
                &mut r,
                200.,
                Controls {
                    fire: true,
                    steer,
                    ..Default::default()
                },
            );
            assert_eq!(r.phase, Phase::Crashed);
        }
    }
}

#[test]
fn coasting_down_one_lane_does_not_bypass_the_course() {
    for course in Course::ALL {
        for offset in [-9., -7., 2.5, 7., 9.] {
            let mut r = Run::new(course);
            r.start_riding();
            r.x = offset;
            advance(
                &mut r,
                160.,
                Controls {
                    fire: true,
                    ..Default::default()
                },
            );
            assert_eq!(r.phase, Phase::Crashed, "{course:?} at offset {offset}");
        }
    }
}

#[test]
fn ramp_approach_uses_the_lip_and_keeps_the_spin() {
    let mut r = riding();
    r.land = 0.;
    r.objects.push(Object::new(Kind::Ramp, 0., 15.));
    let c = Controls {
        jump: true,
        spin: true,
        ..Default::default()
    };
    advance(&mut r, 0.75, c);
    assert!(!r.flight.airborne());
    assert!(r.ramp_rise > 0.);
    advance(&mut r, 0.37, c);
    assert!(r.flight.airborne());
    assert!(r.flight.ramp);
    advance(
        &mut r,
        1.6,
        Controls {
            spin: true,
            ..Default::default()
        },
    );
    assert_eq!(r.best_spin, 1080);
}

// Sampled every 100ms like a player tapping digital controls. Aim for each
// marked line, react to nearby hazards, use a burst when the reticle appears.
fn play(r: &Run) -> Controls {
    let mut steer = 0.;
    let mut jump = false;
    let mut drink = false;
    let visible = |obj: &&Object| !obj.spent && obj.s > r.s && obj.s < r.s + 38.;
    let next = r
        .objects
        .iter()
        .filter(visible)
        .find(|o| matches!(o.kind, Kind::Ramp | Kind::Star(_) | Kind::Bottle));
    let mut target = next.map_or(r.x, |obj| obj.x);
    for obj in r.objects.iter().filter(visible).rev() {
        let dx = (r.x - obj.x).abs();
        let t = (obj.s - r.s) / r.speed;
        match obj.kind {
            Kind::Log | Kind::Rock
                if dx < obj.kind.bounds().0 + 0.9 && t < 0.68 && !r.flight.airborne() =>
            {
                jump = true
            }
            Kind::Pine if t < 1. && (target - obj.x).abs() < 2.2 => {
                target = obj.x + if r.x > obj.x { 3. } else { -3. };
            }
            Kind::Bear if obj.hp > 0 && dx < 2.5 && t < 0.57 && r.reload > 0. => drink = true,
            _ => {}
        }
    }
    let dx =
        target.clamp(-6.8, 6.8) - r.x - r.velocity * if r.flight.airborne() { 0.24 } else { 0.14 };
    if dx.abs() > 0.85 {
        steer = dx.signum();
    }
    Controls {
        steer,
        jump,
        drink,
        spin: jump
            || r.flight.airborne()
            || r.objects.iter().any(|o| {
                o.kind == Kind::Ramp && !o.spent && (o.x - r.x).abs() < 2.51 && o.s - r.s < 9.
            }),
        fire: r.target.is_some(),
        reload: r.target.is_none() && r.ammo < 9,
        ..Default::default()
    }
}

#[test]
fn all_courses_have_a_playable_route() {
    for course in Course::ALL {
        let mut r = Run::new(course);
        let mut held = false;
        let mut replay = String::new();
        for _ in 0..2000 {
            let mut c = play(&r);
            c.jump = c.spin && !held;
            held = c.spin;
            let keys = (if c.steer < 0. {
                1
            } else if c.steer > 0. {
                2
            } else {
                0
            }) | u8::from(c.spin) << 2
                | u8::from(c.fire) << 3
                | u8::from(c.reload) << 4
                | u8::from(c.drink) << 5;
            replay.push_str(&format!("{keys}\n"));
            advance(&mut r, 0.1, c);
            if matches!(r.phase, Phase::Crashed | Phase::Finished) {
                break;
            }
        }
        println!(
            "{course:?} {:?} {} m, {} health, {} bears, {} stars, {} points, {}°",
            r.phase, r.s, r.health, r.bears, r.stars, r.score, r.best_spin
        );
        if let Some(path) = std::env::var_os("SHRED_REPLAY_DIR") {
            let folder = std::path::PathBuf::from(path);
            std::fs::write(folder.join(format!("{course:?}.txt")), replay).unwrap();
            std::fs::write(
                folder.join(format!("{course:?}.result")),
                format!("{} {}", r.score, r.millis()),
            )
            .unwrap();
        }
        assert_eq!(r.phase, Phase::Finished);
        assert_eq!(r.s, course.length());
        assert_eq!(r.best_spin, 1080);
        assert!(r.bears > 20 && r.stars > 60);
        let score = r.score;
        advance(&mut r, 3., Controls::default());
        assert_eq!(score, r.score);
    }
}
