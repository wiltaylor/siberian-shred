use crate::run::Controls;
use macroquad::prelude::*;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn shred_touch() -> bool;
    fn shred_blur() -> bool;
    fn shred_fullscreen_available() -> bool;
    fn shred_fullscreen();
    fn shred_inset(index: usize) -> f32;
    fn shred_ready();
}

pub fn ready() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        shred_ready()
    };
}

#[derive(Clone, Copy)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub touch: bool,
}

impl View {
    pub fn new(touch: bool) -> Self {
        let w = screen_width().max(1.);
        let h = screen_height().max(1.);
        #[cfg(target_arch = "wasm32")]
        let [top, right, bottom, left] = std::array::from_fn(|i| unsafe { shred_inset(i) });
        #[cfg(not(target_arch = "wasm32"))]
        let (top, right, bottom, left) = (0., 0., 0., 0.);
        Self {
            w,
            h,
            top,
            left,
            right: w - right,
            bottom: h - bottom,
            touch,
        }
    }

    pub fn portrait(&self) -> bool {
        self.w < self.h * 1.04
    }

    pub fn safe_w(&self) -> f32 {
        self.right - self.left
    }

    pub fn safe_h(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn hud_scale(&self) -> f32 {
        (self.safe_h() / 820.)
            .min(self.safe_w() / 980.)
            .clamp(0.51, 1.62)
    }

    pub fn pause_button(&self) -> Rect {
        let s = self.hud_scale();
        let size = (54. * s).max(if self.touch { 39. } else { 32. });
        Rect::new(self.right - 23. * s - size, self.top + 23. * s, size, size)
    }
}

#[derive(Clone, Copy)]
pub struct Pad {
    pub left: Vec2,
    pub right: Vec2,
    pub tuck: Vec2,
    pub brake: Vec2,
    pub fire: Vec2,
    pub jump: Vec2,
    pub drink: Vec2,
    pub r: f32,
}

impl Pad {
    pub fn layout(v: View) -> Self {
        let r = (v.safe_w() / 12.8).min(v.safe_h() / 10.5).clamp(20., 49.);
        let down = v.bottom - r * 1.65;
        let a = v.left + r * 1.55;
        let b = v.right - r * 1.78;
        Self {
            left: vec2(a, down),
            right: vec2(a + r * 2.22, down),
            brake: vec2(a, down - r * 1.99),
            tuck: vec2(a + r * 2.22, down - r * 1.99),
            fire: vec2(b, down - r * 0.1),
            jump: vec2(b - r * 2.48, down),
            drink: vec2(b - r * 0.35, down - r * 2.42),
            r,
        }
    }
}

#[derive(Default)]
pub struct Input {
    pub pointer: Vec2,
    pub taps: Vec<Vec2>,
    pub fingers: Vec<Vec2>,
    active: Vec<u64>,
    pub touch: bool,
    pub blurred: bool,
    pub fullscreen_available: bool,
    #[cfg(not(target_arch = "wasm32"))]
    fullscreen: bool,
}

impl Input {
    pub fn new() -> Self {
        simulate_mouse_with_touch(false);
        #[cfg(target_arch = "wasm32")]
        let (touch, fullscreen_available) =
            unsafe { (shred_touch(), shred_fullscreen_available()) };
        #[cfg(not(target_arch = "wasm32"))]
        let (touch, fullscreen_available) = (false, true);
        Self {
            touch,
            fullscreen_available,
            ..Self::default()
        }
    }

    pub fn toggle_fullscreen(&mut self) {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            shred_fullscreen()
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.fullscreen = !self.fullscreen;
            set_fullscreen(self.fullscreen);
        }
    }

    pub fn read(&mut self) -> View {
        self.taps.clear();
        self.fingers.clear();
        self.blurred = get_frame_time() > 0.75;
        #[cfg(target_arch = "wasm32")]
        unsafe {
            self.blurred |= shred_blur()
        };
        self.pointer = mouse_position().into();
        if is_mouse_button_pressed(MouseButton::Left) {
            self.taps.push(self.pointer);
        }
        let mut active = vec![];
        for finger in touches() {
            let pos = finger.position / screen_dpi_scale();
            self.touch = true;
            // A tap may start and end between two frames. Use first sight of
            // its id, not just TouchPhase::Started, so short touches work too.
            if !self.active.contains(&finger.id) && finger.phase != TouchPhase::Cancelled {
                self.taps.push(pos);
            }
            if !matches!(finger.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                active.push(finger.id);
                self.fingers.push(pos);
            }
        }
        self.active = active;
        if self.touch {
            self.pointer = self.taps.first().copied().unwrap_or(vec2(-100., -100.));
        }
        View::new(self.touch)
    }

    pub fn tapped(&self, area: Rect) -> bool {
        self.taps.iter().any(|p| area.contains(*p))
    }

    pub fn controls(&self, pad: Pad) -> Controls {
        use KeyCode::*;
        let down = |a, b| is_key_down(a) || is_key_down(b);
        let mut c = Controls {
            steer: (down(D, Right) as i8 - down(A, Left) as i8) as f32,
            pace: (down(W, Up) as i8 - down(S, Down) as i8) as f32,
            jump: is_key_pressed(Space) || is_key_pressed(K),
            spin: down(Space, K),
            fire: down(J, X)
                || is_key_down(LeftControl)
                || is_mouse_button_down(MouseButton::Left)
                || is_mouse_button_pressed(MouseButton::Left)
                || is_key_pressed(J)
                || is_key_pressed(X),
            drink: is_key_pressed(V)
                || is_key_pressed(L)
                || is_mouse_button_pressed(MouseButton::Right),
            reload: is_key_pressed(R),
        };
        if self.touch {
            let near = |p: Vec2, q: Vec2, radius: f32| p.distance(q) <= pad.r * radius;
            for p in self.fingers.iter().chain(self.taps.iter()).copied() {
                if near(p, pad.left, 1.15) {
                    c.steer = -1.;
                } else if near(p, pad.right, 1.15) {
                    c.steer = 1.;
                } else if near(p, pad.brake, 1.0) {
                    c.pace = -1.;
                } else if near(p, pad.tuck, 1.0) {
                    c.pace = 1.;
                } else if near(p, pad.fire, 1.39) {
                    c.fire = true;
                } else if near(p, pad.jump, 1.15) {
                    c.spin = true;
                }
            }
            c.jump |= self.taps.iter().any(|p| near(*p, pad.jump, 1.16));
            c.drink |= self.taps.iter().any(|p| near(*p, pad.drink, 1.06));
        }
        c
    }
}
