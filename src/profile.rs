//! Small, non-essential local save. The web host stores it under this site's path.
use crate::course::Course;

#[derive(Clone, Copy, Default)]
pub struct Record {
    pub score: u32,
    pub millis: u32,
}

#[derive(Default)]
pub struct Profile {
    pub records: [Record; 3],
    pub selected: usize,
    pub muted: bool,
    pub no_music: bool,
}

impl Profile {
    pub fn load() -> Self {
        let mut profile = Self::default();
        let data = storage::load();
        profile.selected = (data[0] as usize).min(2);
        profile.muted = data[1] & 1 != 0;
        profile.no_music = data[1] & 2 != 0;
        for (i, record) in profile.records.iter_mut().enumerate() {
            record.score = data[2 + i * 2];
            record.millis = data[3 + i * 2];
        }
        profile
    }

    pub fn course(&self) -> Course {
        Course::ALL[self.selected]
    }

    pub fn record(&self) -> Record {
        self.records[self.selected]
    }

    pub fn update(&mut self, score: u32, time: Option<u32>) -> bool {
        let rec = &mut self.records[self.selected];
        let high = score > rec.score;
        rec.score = rec.score.max(score);
        if let Some(ms) = time {
            if rec.millis == 0 || ms < rec.millis {
                rec.millis = ms;
            }
        }
        self.save();
        high
    }

    pub fn save(&self) {
        let mut data = [0; 8];
        data[0] = self.selected as u32;
        data[1] = u32::from(self.muted) + 2 * u32::from(self.no_music);
        for (i, record) in self.records.iter().enumerate() {
            data[2 + i * 2] = record.score;
            data[3 + i * 2] = record.millis;
        }
        storage::store(data);
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn shred_load(index: usize) -> u32;
        fn shred_save(data: *const u32);
    }

    pub fn load() -> [u32; 8] {
        std::array::from_fn(|i| unsafe { shred_load(i) })
    }

    pub fn store(data: [u32; 8]) {
        // The host copies all eight words before this call returns.
        unsafe { shred_save(data.as_ptr()) }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::{env, fs, path::PathBuf};

    fn path() -> Option<PathBuf> {
        env::var_os("XDG_DATA_HOME")
            .or_else(|| env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
            .map(|p| p.join("siberian-shred/records.txt"))
    }

    pub fn load() -> [u32; 8] {
        let contents = path()
            .and_then(|p| fs::read_to_string(p).ok())
            .unwrap_or_default();
        let mut iter = contents.split_whitespace();
        std::array::from_fn(|_| iter.next().and_then(|v| v.parse().ok()).unwrap_or(0))
    }

    pub fn store(data: [u32; 8]) {
        if let Some(path) = path() {
            let text = data.map(|v| v.to_string()).join(" ");
            if fs::create_dir_all(path.parent().unwrap()).is_ok() {
                let _ = fs::write(path, text);
            }
        }
    }
}
