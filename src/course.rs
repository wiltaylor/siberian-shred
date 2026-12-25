//! Course geometry and the authored sequence of lines, jumps and ambushes.
//! Distances are metres downhill. Offsets are measured from the trail centre.
use std::f32::consts::TAU;

pub const GATE_SPACING: usize = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Course {
    Sayan,
    Altai,
    Ural,
}

impl Course {
    pub const ALL: [Course; 3] = [Self::Sayan, Self::Altai, Self::Ural];

    pub fn name(self) -> &'static str {
        match self {
            Self::Sayan => "SAYAN PASS",
            Self::Altai => "ALTAI RIDGE",
            Self::Ural => "POLAR URALS",
        }
    }

    pub fn region(self) -> &'static str {
        match self {
            Self::Sayan => "SIBERIA",
            Self::Altai => "ALTAI",
            Self::Ural => "YAMAL",
        }
    }

    pub fn difficulty(self) -> &'static str {
        match self {
            Self::Sayan => "EASY",
            Self::Altai => "HARD",
            Self::Ural => "EXPERT",
        }
    }

    pub fn length(self) -> f32 {
        [1800., 2400., 3000.][self as usize]
    }

    pub fn next(self, direction: isize) -> Self {
        Self::ALL[(self as isize + direction).rem_euclid(3) as usize]
    }

    pub fn center(self, s: f32) -> f32 {
        let d = self as usize as f32;
        let p = s * (1.0 + 0.12 * d);
        14.0 * (p * 0.014 + d * 2.0).sin()
            + 22.0 * (p * 0.0061 + d * 4.0).sin()
            + (3.0 + d) * (p * 0.029 - d).sin()
    }

    pub fn heading(self, s: f32) -> f32 {
        (self.center(s + 2.0) - self.center(s - 2.0)) * 0.25
    }

    pub fn bend(self, s: f32) -> f32 {
        (self.heading(s + 4.) - self.heading(s - 4.)) * 0.125
    }

    pub fn height(self, s: f32) -> f32 {
        let d = self as usize as f32;
        -s * (0.216 + 0.018 * d)
            + 2.2 * (s * 0.033 + d).sin()
            + 3.2 * (s * 0.016 - d).sin()
            + 0.37 * (s * 0.081).sin()
    }

    pub fn grade(self, s: f32) -> f32 {
        (self.height(s + 2.0) - self.height(s - 2.0)) * 0.25
    }

    pub fn width(self, s: f32) -> f32 {
        11.5 - self as usize as f32 * 0.85 + 1.6 * (s * 0.025).sin()
    }

    pub fn bank(self, s: f32, x: f32) -> f32 {
        (x.abs() - self.width(s) * 0.72).max(0.)
    }

    pub fn ground(self, s: f32, x: f32) -> f32 {
        let edge = self.bank(s, x);
        self.height(s) + edge * edge.min(8.0) * 0.038
    }

    pub fn objects(self) -> Vec<Object> {
        use Kind::*;
        let mut objects = Vec::new();
        let level = self as usize;
        let mut add = |s: f32, x: f32, kind: Kind| {
            objects.push(Object::new(kind, x, s));
        };

        // Safe introduction before the first attack and a clear centre-line jump.
        for i in 0..4 {
            add(12. + 7. * i as f32, 0., Star(1.0));
        }
        add(42., -5.5, Rock);
        add(61., 3.5, Bear);
        add(72., 6.5, Pine);
        add(80., -3.5, Bottle);
        add(95., -5., Pine);
        add(99., 5., Rock);
        add(115., 0., Ramp);
        for (i, h) in [3., 5.4, 6.3, 5.2, 2.8].into_iter().enumerate() {
            add(120. + i as f32 * 6., 0., Star(h));
        }
        add(136., 0., Log);
        add(158., 6., Pine);
        add(174., -5., Bear);

        for i in 0..(self.length() as usize / 200 - 1) {
            let s = 200. + i as f32 * 200.;
            let mirror = if (i + level) % 2 == 1 { -1. } else { 1. };
            let layout = (i + level * 2) % 5;
            let ramp_x = [4.0, -4.0, 0.0, 5.0, -3.6][layout] * mirror;
            let line_x = [-4.5, 3.5, 0.0, -5.0, 3.0][layout] * mirror;
            for j in 0..5 {
                let t = j as f32 / 4.;
                let x = line_x + (t * TAU * 0.5).sin() * 1.5 * mirror;
                add(s + 4. + 7. * j as f32, x, Star(1.0));
            }
            let outside = if line_x > 0. { -1. } else { 1. };
            add(s + 12., outside * 4., if i % 2 == 0 { Pine } else { Log });
            add(s + 37., outside * 6., Rock);
            // Alternate a slalom and a hop line. Leave the path marked by
            // stars clear, but don't let a rider coast down the middle.
            match layout {
                0 => add(s + 24., 0., Rock),
                1 => add(s + 18., 0., Pine),
                2 => add(s + 45., 0., Log),
                3 => add(s + 18., 0., Pine),
                _ => add(s + 29., -0.65 * mirror, Rock),
            }
            add(s + 54., -outside * 3., Bear);
            if i >= 2 || level > 0 {
                add(s + 57. + 4. * level as f32, outside * 6., Bear);
            }
            if level > 0 || i % 2 == 0 {
                add(s + 69., -mirror * 5.5, if i % 3 == 2 { Pine } else { Rock });
            }
            let bottle_x = if layout == 1 {
                -mirror * 3.
            } else {
                mirror * 3.
            };
            add(s + 77., bottle_x, Bottle);
            for j in 0..3 {
                add(s + 86. + j as f32 * 7., ramp_x, Star(1.0));
            }
            add(s + 110., ramp_x, Ramp);
            add(s + 110., if ramp_x >= 0. { -5.5 } else { 5.5 }, Pine);
            if level > 0 && ramp_x.abs() > 3. {
                add(s + 108., 0., Rock);
            }
            for (j, h) in [3.3, 5.4, 6.2, 5.4, 3.3].into_iter().enumerate() {
                add(s + 116. + j as f32 * 6., ramp_x, Star(h));
            }
            add(s + 130., ramp_x, if layout == 3 { Rock } else { Log });
            if level == 2 || i % 3 == 1 {
                add(s + 147., -mirror * 4., Bear);
            }
            add(s + 160., mirror * 5.5, Rock);
            add(s + 172., -mirror * 3., Bear);
            if i > 3 || level == 2 {
                add(s + 178., mirror * 4., Bear);
            }
            if level > 0 && i + 2 < self.length() as usize / 200 {
                add(s + 187., mirror * 1.0, if layout == 0 { Log } else { Pine });
            }
        }
        objects.sort_by(|a, b| a.s.total_cmp(&b.s));
        objects
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Pine,
    Rock,
    Log,
    Ramp,
    Star(f32),
    Bottle,
    Bear,
}

impl Kind {
    /// Half-width and height for a collision with the board.
    pub fn bounds(self) -> (f32, f32) {
        match self {
            Self::Pine => (1.04, 9.0),
            Self::Rock => (1.47, 1.35),
            Self::Log => (3.55, 0.92),
            Self::Ramp => (2.55, 0.55),
            Self::Star(_) => (1.75, 1.85),
            Self::Bottle => (1.9, 1.9),
            Self::Bear => (1.67, 1.62),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Object {
    pub kind: Kind,
    pub x: f32,
    pub s: f32,
    pub hp: u8,
    pub flash: f32,
    pub velocity: f32,
    pub active: bool,
    pub spent: bool,
}

impl Object {
    pub fn new(kind: Kind, x: f32, s: f32) -> Self {
        Self {
            kind,
            x,
            s,
            hp: 3,
            flash: 0.,
            velocity: 0.,
            active: false,
            spent: false,
        }
    }
}
