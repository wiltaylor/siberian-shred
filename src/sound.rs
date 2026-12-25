//! The same mix drives both the desktop mixer and the Web Audio host.
use crate::run::{Cue, Phase, Run};

// Keep this order in sync with clips! below.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Descent,
    Wind,
    Rotors,
    Rifle,
    Growl,
    Drink,
    Reload,
    Crunch,
    Chime,
}

use Sound::*;

macro_rules! clips {
    ($ext:literal) => {{
        macro_rules! clip {
            ($name:literal) => {
                include_bytes!(concat!("../assets/audio/", $name, ".", $ext)) as &[u8]
            };
        }
        [
            clip!("descent"),
            clip!("powder"),
            clip!("rotors"),
            clip!("rifle"),
            clip!("roar"),
            clip!("bottle"),
            clip!("reload"),
            clip!("crash"),
            clip!("pickup"),
        ]
    }};
}

#[cfg(not(target_arch = "wasm32"))]
mod device {
    use super::Sound;
    use quad_snd::{AudioContext, PlaySoundParams, Sound as Clip};

    // quad-snd opens ALSA on a worker thread and panics if neither device
    // exists. Probe the same two names without waiting for a busy device.
    #[cfg(target_os = "linux")]
    pub fn available() -> bool {
        use quad_alsa_sys::{snd_pcm_close, snd_pcm_open, SND_PCM_STREAM_PLAYBACK};
        const NONBLOCK: i32 = 1;
        [c"default", c"pipewire"].iter().any(|device| {
            let mut pcm = std::ptr::null_mut();
            // The name is NUL terminated. ALSA initializes pcm only on success.
            unsafe {
                if snd_pcm_open(&mut pcm, device.as_ptr(), SND_PCM_STREAM_PLAYBACK, NONBLOCK) < 0 {
                    return false;
                }
                snd_pcm_close(pcm);
            }
            true
        })
    }

    pub struct Mixer {
        ctx: AudioContext,
        clips: [Clip; 9],
    }

    impl Mixer {
        pub fn new() -> Self {
            let ctx = AudioContext::new();
            let clips = clips!("ogg").map(|bytes| Clip::load(&ctx, bytes));
            Self { ctx, clips }
        }

        pub fn play(&self, sound: Sound, volume: f32, looped: bool) {
            self.clips[sound as usize].play(&self.ctx, PlaySoundParams { volume, looped });
        }

        pub fn gain(&self, sound: Sound, volume: f32) {
            self.clips[sound as usize].set_volume(&self.ctx, volume);
        }

        pub fn stop(&self, sound: Sound) {
            self.clips[sound as usize].stop(&self.ctx);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod device {
    use super::Sound;

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn shred_audio_init(id: usize, data: *const u8, len: usize);
        fn shred_play(id: usize, volume: f32, looped: bool);
        fn shred_gain(id: usize, volume: f32);
        fn shred_stop(id: usize);
    }

    pub struct Mixer;

    impl Mixer {
        pub fn new() -> Self {
            for (id, bytes) in clips!("mp3").iter().enumerate() {
                // The browser makes its own copy before starting asynchronous decoding.
                unsafe { shred_audio_init(id, bytes.as_ptr(), bytes.len()) };
            }
            Self
        }

        pub fn play(&self, sound: Sound, volume: f32, looped: bool) {
            unsafe { shred_play(sound as usize, volume, looped) }
        }

        pub fn gain(&self, sound: Sound, volume: f32) {
            unsafe { shred_gain(sound as usize, volume) }
        }

        pub fn stop(&self, sound: Sound) {
            unsafe { shred_stop(sound as usize) }
        }
    }
}

pub struct Audio {
    mixer: Option<device::Mixer>,
    muted: bool,
    music: f32,
    wind: f32,
}

impl Audio {
    pub fn new(muted: bool) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let silent = std::env::var_os("SHRED_SILENT").is_some();
        #[cfg(target_os = "linux")]
        let silent = silent || !device::available();
        #[cfg(target_arch = "wasm32")]
        let silent = false;
        let mixer = (!silent).then(device::Mixer::new);
        if let Some(m) = &mixer {
            m.play(Descent, 0., true);
            m.play(Wind, 0., true);
        }
        Self {
            mixer,
            muted,
            music: 0.,
            wind: 0.,
        }
    }

    pub fn effect(&self, sound: Sound, gain: f32) {
        if let Some(m) = self.mixer.as_ref().filter(|_| !self.muted) {
            m.play(sound, gain, false);
        }
    }

    pub fn mute(&mut self, muted: bool) {
        self.muted = muted;
        if let Some(m) = &self.mixer {
            for sound in [Rotors, Rifle, Growl, Drink, Reload, Crunch, Chime] {
                m.stop(sound);
            }
        }
    }

    pub fn stop_rotors(&self) {
        if let Some(m) = &self.mixer {
            m.stop(Rotors);
        }
    }

    pub fn update(&mut self, ride: Option<&Run>, paused: bool, no_music: bool, dt: f32) {
        let Some(mixer) = &self.mixer else { return };
        let music = if no_music || self.muted || ride.is_none() {
            0.
        } else if paused {
            0.05
        } else if ride.is_some_and(|r| r.phase == Phase::Drop) {
            0.12
        } else {
            0.34
        };
        let wind = match ride {
            Some(r) if !paused && r.phase == Phase::Ride && !self.muted => {
                if r.flight.airborne() {
                    0.06
                } else {
                    (0.10 + r.speed * 0.0035 + r.lean.abs() * 0.15).min(0.36)
                }
            }
            _ => 0.,
        };
        for (target, gain, sound) in [
            (music, &mut self.music, Descent),
            (wind, &mut self.wind, Wind),
        ] {
            if (*gain - target).abs() > 0.0001 {
                *gain += (target - *gain) * (dt * 8.).min(1.);
                if self.muted || (target - *gain).abs() < 0.001 {
                    *gain = target;
                }
                mixer.gain(sound, *gain);
            }
        }
    }

    pub fn cue(&self, event: Cue) {
        let (clip, gain) = match event {
            Cue::Shot => (Rifle, 0.38),
            Cue::Drink => (Drink, 0.63),
            Cue::Roar => (Growl, 0.45),
            Cue::Impact => (Crunch, 0.91),
            Cue::Land => (Crunch, 0.42),
            Cue::Reload => (Reload, 0.55),
            Cue::Pickup => (Chime, 0.20),
            Cue::Finish => (Chime, 0.45),
            Cue::Down => (Crunch, 0.6),
            Cue::TakeOff => (Crunch, 0.21),
        };
        self.effect(clip, gain);
    }
}
