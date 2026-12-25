//! Fixed-step simulation. All collision, scoring and steering use course coordinates,
//! independent of presentation, screen shape, input device and frame rate.
use crate::course::{Course, Kind, Object, GATE_SPACING};
use std::f32::consts::{PI, TAU};

pub const STEP: f32 = 1. / 120.;
pub const DROP_TIME: f32 = 3.8;
pub const MAG_SIZE: u8 = 30;
pub const HEALTH: u8 = 4;
pub const CAPACITY: u8 = 3;
pub const BOOST_TIME: f32 = 4.;
pub const DRINK_TIME: f32 = 0.7;
pub const RELOAD_TIME: f32 = 1.25;
pub const SHOT_TIME: f32 = 0.115;
pub const RAMP_HEIGHT: f32 = 1.17;
pub const RAMP_LENGTH: f32 = 5.;
const GRAVITY: f32 = 17.;

#[derive(Default, Clone, Copy)]
pub struct Controls {
    pub steer: f32,
    pub pace: f32,
    pub jump: bool,
    pub spin: bool,
    pub fire: bool,
    pub drink: bool,
    pub reload: bool,
}

impl Controls {
    pub fn clear_edges(&mut self) {
        self.drink = false;
        self.reload = false;
        self.jump = false;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Drop,
    Ride,
    Crashed,
    Finished,
}

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Shot,
    Reload,
    Drink,
    Roar,
    Impact,
    Land,
    Pickup,
    TakeOff,
    Down,
    Finish,
}

#[derive(Clone, Copy)]
pub struct Beam {
    pub x: f32,
    pub s: f32,
    pub height: f32,
    pub hit: bool,
}

#[derive(Default)]
pub struct Flight {
    pub height: f32,
    pub t: f32,
    pub duration: f32,
    pub angle: f32,
    pub sign: f32,
    pub spins: u32,
    pub ramp: bool,
    flip: Option<Flip>,
}

struct Flip {
    front: bool,
    start: f32,
}

impl Flight {
    pub fn airborne(&self) -> bool {
        self.duration > 0.
    }

    pub fn progress(&self) -> f32 {
        if self.airborne() {
            self.t / self.duration
        } else {
            0.
        }
    }

    pub fn flip_angle(&self) -> f32 {
        let Some(flip) = &self.flip else { return 0. };
        let t = ((self.progress() - flip.start) / (1. - flip.start)).clamp(0., 1.);
        let smooth = t * t * (3. - 2. * t);
        if flip.front {
            -TAU * smooth
        } else {
            TAU * smooth
        }
    }

    pub fn trick(&self) -> Option<String> {
        match (&self.flip, self.spins * 360) {
            (None, 0) => None,
            (None, angle) => Some(format!("{angle}°")),
            (Some(flip), 0) => Some(if flip.front { "FRONTFLIP" } else { "BACKFLIP" }.into()),
            (Some(flip), angle) => {
                let side = if flip.front { "FRONT" } else { "BACK" };
                Some(format!("{side} FLIP {angle}°"))
            }
        }
    }

    fn take_off(ramp: bool, steer: f32, speed: f32) -> Self {
        let duration = if ramp {
            1.55 + (speed - 22.) * 0.008
        } else {
            1.0
        };
        Self {
            ramp,
            duration,
            height: if ramp { RAMP_HEIGHT } else { 0. },
            sign: if steer < 0. { -1. } else { 1. },
            ..Self::default()
        }
    }

    /// Releasing the button completes the current spin. Each launch has enough
    /// airtime for a whole number of turns, so a last-frame tap cannot snap the pose.
    fn advance(&mut self, input: Controls) -> bool {
        self.t += STEP;
        let p = self.progress();
        // A flip commits in the first quarter of a ramp flight. The remaining
        // time is always enough to rotate the full turn and level the board.
        if self.ramp && self.flip.is_none() && p < 0.25 && input.pace.abs() > 0.5 {
            self.flip = Some(Flip {
                front: input.pace > 0.,
                start: p,
            });
        }
        self.height = 0.5 * GRAVITY * self.t * (self.duration - self.t).max(0.);
        if self.ramp {
            self.height += RAMP_HEIGHT * (1. - p).max(0.);
        }
        let max_spins = if self.ramp { 3 } else { 1 };
        let turns = p * max_spins as f32;
        if input.spin && turns <= self.spins as f32 + 0.25 {
            self.spins = (turns.ceil() as u32).min(max_spins);
        }
        self.angle = turns.min(self.spins as f32) * self.sign * TAU;
        p >= 1.
    }
}

pub struct Run {
    pub course: Course,
    pub phase: Phase,
    pub drop_time: f32,
    pub end_time: f32,
    pub time: f32,
    pub s: f32,
    pub x: f32,
    pub velocity: f32,
    pub speed: f32,
    pub lean: f32,
    pub tuck: f32,
    pub flight: Flight,
    pub ramp_rise: f32,
    pub on_edge: f32,
    pub land: f32,
    pub health: u8,
    pub hurt: f32,
    pub drinks: u8,
    pub boost: f32,
    pub ammo: u8,
    pub reload: f32,
    pub cooldown: f32,
    pub target: Option<usize>,
    pub beam: Option<Beam>,
    pub objects: Vec<Object>,
    pub bears: u32,
    pub stars: u32,
    pub best_spin: u32,
    pub streak: u32,
    pub score: u32,
    pub message: String,
    pub message_time: f32,
    pub cues: Vec<Cue>,
    distance_points: f32,
    jump_buffer: f32,
}

impl Run {
    pub fn new(course: Course) -> Self {
        Self {
            course,
            phase: Phase::Drop,
            drop_time: 0.,
            end_time: 0.,
            time: 0.,
            s: 0.,
            x: 0.,
            velocity: 0.,
            speed: 15.,
            lean: 0.,
            tuck: 0.,
            flight: Flight::default(),
            ramp_rise: 0.,
            on_edge: 0.,
            land: 0.,
            health: HEALTH,
            hurt: 0.,
            drinks: 2,
            boost: 0.,
            ammo: MAG_SIZE,
            reload: 0.,
            cooldown: 0.,
            target: None,
            beam: None,
            objects: course.objects(),
            bears: 0,
            stars: 0,
            best_spin: 0,
            streak: 0,
            score: 0,
            message: String::new(),
            message_time: 0.,
            cues: Vec::with_capacity(8),
            distance_points: 0.,
            jump_buffer: 0.,
        }
    }

    pub fn start_riding(&mut self) {
        self.phase = Phase::Ride;
        self.drop_time = DROP_TIME;
        self.land = 0.35;
        self.cues.push(Cue::Land);
    }

    pub fn multiplier(&self) -> u32 {
        (self.streak / 5 + 1).min(5)
    }

    pub fn millis(&self) -> u32 {
        (self.time * 1000.) as u32
    }

    pub fn drinking(&self) -> bool {
        self.boost > BOOST_TIME - DRINK_TIME
    }

    pub fn step(&mut self, input: Controls) {
        match self.phase {
            Phase::Drop => {
                self.drop_time += STEP;
                if self.drop_time >= DROP_TIME {
                    self.start_riding();
                }
            }
            Phase::Ride => self.ride(input),
            Phase::Finished | Phase::Crashed => self.end_time += STEP,
        }
    }

    fn ride(&mut self, input: Controls) {
        self.time += STEP;
        for timer in [
            &mut self.hurt,
            &mut self.boost,
            &mut self.land,
            &mut self.cooldown,
            &mut self.message_time,
            &mut self.jump_buffer,
        ] {
            *timer = (*timer - STEP).max(0.);
        }

        if input.drink && self.drinks > 0 && self.boost <= 0. {
            self.drinks -= 1;
            self.boost = BOOST_TIME;
            self.cues.push(Cue::Drink);
            self.announce("VODKA RUSH");
        }

        let sector = self.s as usize / GATE_SPACING;
        self.steer(input);
        self.jump(input);
        self.bears();
        self.weapon(input);
        self.interactions();

        if self.health == 0 {
            self.phase = Phase::Crashed;
        } else if self.s >= self.course.length() {
            self.phase = Phase::Finished;
            self.s = self.course.length();
            let par = self.s / 18.;
            self.score += 1000 * self.health as u32 + ((par - self.time).max(0.) * 100.) as u32;
            self.cues.push(Cue::Finish);
        } else if self.s as usize / GATE_SPACING > sector {
            if self.health < HEALTH {
                self.health += 1;
                self.announce("GATE   +1 HEART");
            } else {
                self.score += 500;
                self.announce("GATE   +500");
            }
            self.cues.push(Cue::Pickup);
        }
    }

    fn steer(&mut self, input: Controls) {
        let flying = self.flight.airborne();
        let handling = if flying { 3.2 } else { 8. };
        let edge = (self.x.abs() - self.course.width(self.s) + 2.).max(0.);
        let stun = if self.hurt > 1.45 { 0.35 } else { 1.0 };
        let mut target_v = input.steer * (self.speed * 0.53 + 2.2).min(15.5) * stun;
        // An unweighted board drifts wide of a bend and slides off a raised
        // bank. Give the opening lesson a straight line to the first ramp.
        if !flying && input.steer == 0. {
            let turn_in = ((self.s - 180.) / 60.).clamp(0., 1.);
            let drift = -self.course.bend(self.s) * self.speed * self.speed * 0.5;
            let bank = self.course.bank(self.s, self.x);
            target_v = drift.clamp(-3.5, 3.5) * turn_in - self.x.signum() * bank * 1.6;
        }
        self.velocity += (target_v - self.velocity) * handling * STEP;
        self.lean += (self.velocity / 15.5 - self.lean) * STEP * 10.;
        self.x += self.velocity * STEP;
        let limit = self.course.width(self.s) - 0.2;
        if self.x.abs() > limit {
            self.x = self.x.clamp(-limit, limit);
            self.velocity *= 0.25;
        }
        if self.x.abs() >= limit - 0.38 {
            self.on_edge += STEP;
            if self.on_edge > 0.61 {
                self.on_edge = 0.;
                self.impact(-self.x.signum() * 18.);
            }
        } else {
            self.on_edge = 0.;
        }

        let pace = input.pace;
        self.tuck += (pace - self.tuck) * STEP * 6.;
        let grade = self.course.grade(self.s);
        let speed = 18.5 + self.course as usize as f32 * 1.6 - 18. * grade
            + if self.boost > 0. { 8. } else { 0. }
            + if pace > 0. { 5.0 * pace } else { 11. * pace }
            - self.lean.abs() * 2.3
            - edge * 3.;
        let accel = if speed > self.speed { 0.92 } else { 1.9 };
        if !flying {
            self.speed += (speed.clamp(9., 39.) - self.speed) * STEP * accel;
        }
        let ds = self.speed * STEP;
        self.s += ds;
        self.distance_points += ds * (1. + self.tuck.max(0.));
        let earned = self.distance_points.floor();
        self.distance_points -= earned;
        self.score += earned as u32;
    }

    fn jump(&mut self, input: Controls) {
        // A held jump on the approach primes the spin instead of jumping
        // prematurely and missing the kicker by a fraction of a second.
        self.ramp_rise = 0.;
        let approach = if self.flight.airborne() {
            None
        } else {
            self.objects.iter().find(|obj| {
                obj.kind == Kind::Ramp
                    && !obj.spent
                    && (obj.x - self.x).abs() < Kind::Ramp.bounds().0
                    && (obj.s - self.s) <= self.speed * 1.07
            })
        };
        if let Some(ramp) = approach {
            self.ramp_rise = RAMP_HEIGHT * (1. - (ramp.s - self.s) / RAMP_LENGTH).clamp(0., 1.);
            self.jump_buffer = 0.;
        } else if input.jump {
            self.jump_buffer = 0.15;
        }
        if !self.flight.airborne() && self.jump_buffer > 0. && self.land <= 0.15 {
            self.launch(false);
        }
        if self.flight.airborne() && self.flight.advance(input) {
            let flight = std::mem::take(&mut self.flight);
            let spins = flight.spins;
            self.land = 0.27;
            self.cues.push(Cue::Land);
            if let Some(trick) = flight.trick() {
                self.best_spin = self.best_spin.max(spins * 360);
                let bonus = if flight.flip.is_some() { 400 } else { 0 };
                let value = self.earn(150 * spins * spins + bonus);
                self.announce(&format!("{trick}   +{value}"));
            } else if flight.ramp {
                self.earn(100);
            }
        }
    }

    fn launch(&mut self, ramp: bool) {
        self.jump_buffer = 0.;
        self.ramp_rise = 0.;
        self.flight = Flight::take_off(ramp, self.velocity, self.speed);
        self.cues.push(Cue::TakeOff);
    }

    fn bears(&mut self) {
        let mut target = None;
        let mut nearest = f32::INFINITY;
        for (i, bear) in self.objects.iter_mut().enumerate() {
            if bear.kind != Kind::Bear || bear.spent || bear.s - self.s > 50. {
                continue;
            }
            bear.flash = (bear.flash - STEP).max(0.);
            if bear.hp == 0 {
                if bear.flash == 0. {
                    bear.spent = true;
                }
                continue;
            }
            if !bear.active {
                bear.active = true;
                self.cues.push(Cue::Roar);
            }
            let ds = bear.s - self.s;
            let dx = self.x - bear.x;
            let level = self.course as usize as f32;
            let charge = (dx * 1.9).clamp(-5.5 - level, 5.5 + level);
            let response = if ds > 8. { 4.2 } else { 1. };
            bear.velocity += (charge - bear.velocity) * response * STEP;
            bear.x += bear.velocity * STEP;
            bear.s -= (3.6 + 0.9 * level) * STEP;
            let priority = ds + dx.abs() * 0.55;
            if priority < nearest && ds < 32. && ds > 0. && dx.abs() <= 4. + ds * 0.45 {
                nearest = priority;
                target = Some(i);
            }
        }
        self.target = target;
    }

    fn weapon(&mut self, input: Controls) {
        if self.reload > 0. {
            self.reload = (self.reload - STEP).max(0.);
            if self.reload == 0. {
                self.ammo = MAG_SIZE;
            }
            return;
        }
        if self.drinking() {
            return;
        }
        if (input.reload && self.ammo < MAG_SIZE) || self.ammo == 0 {
            self.reload = RELOAD_TIME;
            self.cues.push(Cue::Reload);
            return;
        }
        if !input.fire || self.cooldown > 0. {
            return;
        }
        self.cooldown = SHOT_TIME;
        self.ammo -= 1;
        self.cues.push(Cue::Shot);
        if let Some(id) = self.target {
            let obj = &mut self.objects[id];
            obj.hp -= 1;
            obj.flash = 0.11;
            self.beam = Some(Beam {
                x: obj.x,
                s: obj.s,
                height: 1.1,
                hit: true,
            });
            if obj.hp == 0 {
                self.defeat(id);
            }
        } else {
            self.beam = Some(Beam {
                x: self.x + 8. * self.lean + (self.time * 54.).sin(),
                s: self.s + 49.,
                height: 0.65,
                hit: false,
            });
        }
    }

    fn defeat(&mut self, id: usize) {
        self.objects[id].hp = 0;
        self.objects[id].flash = 0.48;
        self.target = None;
        self.bears += 1;
        let value = self.earn(if self.flight.airborne() { 500 } else { 250 });
        self.announce(&format!("BEAR DOWN   +{value}"));
        self.cues.push(Cue::Down);
    }

    fn impact(&mut self, impulse: f32) {
        if self.hurt > 0. || self.boost > 0. {
            return;
        }
        self.hurt = 1.85;
        self.health -= 1;
        self.streak = 0;
        self.speed = 8.;
        self.velocity = impulse;
        self.flight = Flight::default();
        self.cues.push(Cue::Impact);
        self.message_time = 0.;
    }

    fn interactions(&mut self) {
        for i in 0..self.objects.len() {
            let obj = self.objects[i];
            if obj.spent || obj.hp == 0 {
                continue;
            }
            let lead = match obj.kind {
                Kind::Bear => 1.65,
                Kind::Rock | Kind::Log | Kind::Pine => 0.62,
                _ => 0.,
            };
            if obj.s - self.s > lead {
                continue;
            }
            self.objects[i].spent = true;
            if self.target == Some(i) {
                self.target = None;
            }
            let (radius, height) = obj.kind.bounds();
            if (obj.x - self.x).abs() > radius {
                continue;
            }
            let y = self.flight.height;
            match obj.kind {
                Kind::Star(h) if (h - y - 0.9).abs() < height => {
                    self.stars += 1;
                    self.earn(50);
                    self.cues.push(Cue::Pickup);
                }
                Kind::Bottle if y < height => {
                    if self.drinks < CAPACITY {
                        self.drinks += 1;
                        self.announce("+1 VODKA");
                    } else {
                        let points = self.earn(100);
                        self.announce(&format!("FULL STOCK   +{points}"));
                    }
                    self.cues.push(Cue::Pickup);
                }
                Kind::Ramp if !self.flight.airborne() => self.launch(true),
                Kind::Bear if y >= height => {
                    self.earn(100);
                    self.announce("BEAR HOP");
                }
                Kind::Bear if self.boost > 0. => {
                    self.objects[i].spent = false;
                    self.defeat(i);
                }
                Kind::Pine | Kind::Rock | Kind::Log | Kind::Bear if y < height => {
                    self.impact(if self.x >= obj.x { 6. } else { -6. });
                }
                _ => (),
            }
        }
    }

    fn announce(&mut self, message: &str) {
        self.message.clear();
        self.message.push_str(message);
        self.message_time = 1.25;
    }

    fn earn(&mut self, points: u32) -> u32 {
        let total = points * self.multiplier();
        self.score += total;
        self.streak += 1;
        total
    }

    pub fn recoil(&self) -> f32 {
        ((self.cooldown / SHOT_TIME - 0.5) * PI).sin() * 0.5 + 0.5
    }
}
