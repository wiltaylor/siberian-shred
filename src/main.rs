mod course;
mod input;
mod profile;
mod render;
mod run;
mod sound;
mod ui;

use input::{Input, Pad};
use macroquad::prelude::*;
use profile::Profile;
use render::{
    geometry::{rgb, INDICES, VERTICES},
    Scene,
};
use run::{Controls, Phase, Run, STEP};
use sound::{Audio, Sound};
use ui::{Action, Art, Ui};

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    Playing,
    Paused,
    Results,
}

#[cfg(not(target_arch = "wasm32"))]
fn icon() -> miniquad::conf::Icon {
    let source = image::load_from_memory_with_format(
        include_bytes!("../web/app-192.png"),
        image::ImageFormat::Png,
    )
    .expect("application icon")
    .to_rgba8();
    let pixels = |size| image::imageops::thumbnail(&source, size, size).into_raw();
    miniquad::conf::Icon {
        small: pixels(16).try_into().unwrap(),
        medium: pixels(32).try_into().unwrap(),
        big: pixels(64).try_into().unwrap(),
    }
}

fn window() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "Siberian Shred".into(),
            window_width: 1280,
            window_height: 720,
            window_resizable: true,
            high_dpi: true,
            sample_count: 4,
            #[cfg(not(target_arch = "wasm32"))]
            icon: Some(icon()),
            ..Default::default()
        },
        draw_call_vertex_capacity: VERTICES,
        draw_call_index_capacity: INDICES,
        ..Default::default()
    }
}

struct Game {
    screen: Screen,
    guide: bool,
    profile: Profile,
    run: Run,
    new_high: bool,
    audio: Audio,
    scene: Scene,
    pending: Controls,
    accumulator: f32,
    time: f32,
}

impl Game {
    fn new() -> Self {
        let profile = Profile::load();
        Self {
            screen: Screen::Menu,
            guide: false,
            new_high: false,
            run: Run::new(profile.course()),
            audio: Audio::new(profile.muted),
            profile,
            scene: Scene::new(),
            pending: Controls::default(),
            accumulator: 0.,
            time: 0.,
        }
    }

    fn key_action(&self) -> Action {
        use KeyCode::*;
        let key = is_key_pressed;
        let start = key(Enter) || key(Space);
        let back = key(Escape) || key(P);
        if key(M) {
            return Action::Mute;
        }
        if key(N) {
            return Action::Music;
        }
        if key(F) {
            return Action::Fullscreen;
        }
        if self.guide {
            return if start || back || key(H) {
                Action::Back
            } else {
                Action::None
            };
        }
        match self.screen {
            Screen::Menu if start => Action::Play,
            Screen::Menu if key(Left) || key(A) => Action::Select(-1),
            Screen::Menu if key(Right) || key(D) => Action::Select(1),
            Screen::Playing if back && matches!(self.run.phase, Phase::Drop | Phase::Ride) => {
                Action::Pause
            }
            Screen::Playing
                if self.run.phase == Phase::Drop && self.run.drop_time > 0.21 && start =>
            {
                Action::Skip
            }
            Screen::Paused if start || back => Action::Back,
            Screen::Paused if key(R) => Action::Play,
            Screen::Paused if key(Q) => Action::Home,
            Screen::Menu | Screen::Paused if key(H) => Action::Guide,
            Screen::Results if start || key(R) => Action::Play,
            Screen::Results if back || key(Q) => Action::Home,
            _ => Action::None,
        }
    }

    fn action(&mut self, action: Action, input: &mut Input) {
        let p = &mut self.profile;
        match action {
            Action::None => return,
            Action::Play => {
                self.audio.stop_rotors();
                self.run = Run::new(p.course());
                self.new_high = false;
                self.pending = Controls::default();
                self.accumulator = 0.;
                self.screen = Screen::Playing;
                self.audio.effect(Sound::Rotors, 0.67);
                return;
            }
            Action::Back if self.guide => self.guide = false,
            Action::Back => {
                self.screen = Screen::Playing;
                if self.run.phase == Phase::Drop && self.run.drop_time < 2.7 {
                    self.audio.effect(Sound::Rotors, 0.54);
                }
            }
            Action::Pause => {
                self.screen = Screen::Paused;
                self.audio.stop_rotors();
            }
            Action::Guide => self.guide = true,
            Action::Home => {
                self.audio.stop_rotors();
                self.screen = Screen::Menu;
            }
            Action::Skip => {
                self.audio.stop_rotors();
                self.run.start_riding();
                return;
            }
            Action::Select(dir) => {
                p.selected = p.course().next(dir) as usize;
                p.save();
            }
            Action::Mute => {
                p.muted = !p.muted;
                self.audio.mute(p.muted);
                p.save();
            }
            Action::Music => {
                if p.muted {
                    p.muted = false;
                    p.no_music = false;
                    self.audio.mute(false);
                } else {
                    p.no_music = !p.no_music;
                }
                p.save();
            }
            Action::Fullscreen => input.toggle_fullscreen(),
        }
        if !input.blurred {
            self.audio.effect(Sound::Reload, 0.23);
        }
    }

    fn advance(&mut self, mut controls: Controls, dt: f32) {
        self.accumulator += dt;
        controls.jump |= self.pending.jump;
        controls.drink |= self.pending.drink;
        controls.reload |= self.pending.reload;
        controls.fire |= self.pending.fire;
        self.pending = controls;
        // A whole tap can happen between steps on high-refresh displays.
        if self.accumulator < STEP {
            return;
        }
        let r = &mut self.run;
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            r.step(self.pending);
            self.pending.clear_edges();
            self.scene.track(r);
        }
        self.pending.fire = false;
        for cue in r.cues.drain(..) {
            self.audio.cue(cue);
        }
        if r.end_time > 0.86 {
            self.new_high = self
                .profile
                .update(r.score, (r.phase == Phase::Finished).then(|| r.millis()));
            self.screen = Screen::Results;
        }
    }

    fn frame(&mut self, art: &Art, input: &mut Input) {
        let v = input.read();
        let dt = get_frame_time().clamp(0., 0.10);
        let controls = input.controls(Pad::layout(v));
        self.time += dt;
        let mut action = self.key_action();
        if self.screen == Screen::Playing
            && matches!(self.run.phase, Phase::Drop | Phase::Ride)
            && (input.blurred || input.tapped(v.pause_button()))
        {
            action = Action::Pause;
        }
        if self.screen == Screen::Playing && action != Action::Pause {
            self.advance(controls, dt);
        }
        let lobby = self.screen == Screen::Menu;
        clear_background(if lobby {
            rgb(0x091e2e)
        } else {
            render::sky_color(self.run.course)
        });
        let mut ui = Ui::new(art, input, v);
        if lobby {
            ui.lobby(&self.profile, self.time, self.guide);
        } else {
            let r = &self.run;
            let location = self.scene.draw(r, v);
            let flakes = if r.phase == Phase::Drop {
                r.drop_time
            } else {
                r.time + r.drop_time
            };
            render::flurries(
                v,
                flakes,
                if r.phase == Phase::Drop { 0. } else { r.speed },
                r.course as usize == 2,
            );
            if self.guide {
                ui.guide();
            } else if self.screen == Screen::Playing {
                ui.hud(r, controls, location);
            } else {
                ui.overlay(
                    r,
                    &self.profile,
                    self.screen == Screen::Paused,
                    self.new_high,
                );
            }
        }
        if ui.action() != Action::None {
            action = ui.action();
        }
        self.action(action, input);
        self.audio.update(
            (self.screen != Screen::Menu).then_some(&self.run),
            self.screen == Screen::Paused,
            self.profile.no_music,
            dt,
        );
    }
}

#[macroquad::main(window)]
async fn main() {
    let mut input = Input::new();
    let art = Art::new();
    let mut game = Game::new();
    game.frame(&art, &mut input);
    next_frame().await;
    input::ready();
    loop {
        game.frame(&art, &mut input);
        next_frame().await;
    }
}

#[cfg(test)]
mod tests;
