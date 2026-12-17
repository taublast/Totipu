#![cfg_attr(not(test), windows_subsystem = "windows")]
#[cfg(target_os = "emscripten")]
use browser::system;
use drawnui::skia::{Data, FontMgr, RuntimeEffect, Typeface};
use drawnui::{App, Frame, KeyKind, Modifiers, PointerKind as P};
#[cfg(not(any(target_os = "emscripten", target_os = "android")))]
use std::fs;
use std::path::PathBuf;
mod art;
#[cfg(target_os = "emscripten")]
mod browser;
#[cfg(target_os = "emscripten")]
use browser as store;
#[cfg(not(target_os = "emscripten"))]
use std::fs as store;
mod layout;
mod voice;
use layout::Layout;
mod locale;
use locale::*;

const LETTER_INTERVAL_MS: u32 = 65;
const START_GEMS: i64 = 3;
const LEVEL_GEMS: i64 = 2;
const HINT_COST: i64 = 1;
const LEVELS: &str = include_str!("puzzles.txt");
type Pt = (f32, f32);
type Cell = (usize, usize);
struct Word {
    answer: &'static str,
    cells: Vec<Cell>,
}
struct Game {
    lang: usize,
    choice: usize,
    os: usize,
    dict: Dict,
    settings: bool,
    privacy: bool,
    motion: bool,
    mobile: bool,
    #[cfg(any(target_os = "android", target_os = "ios"))]
    insets: drawnui::Thickness,
    #[cfg(any(target_os = "android", target_os = "ios"))]
    density: f32,
    focus: usize,
    level: usize,
    legacy: bool,
    letters: Vec<char>,
    words: Vec<Word>,
    found: u32,
    hints: u64,
    chain: Vec<usize>,
    drag: Option<Pt>,
    reveal_pending: bool,
    reveal_start: Option<f64>,
    placed: u32,
    placed_at: f64,
    layout: Layout,
    sounds: bool,
    speech: f64,
    call: voice::Call,
    msg: String,
    until: f64,
    pending: bool,
    burst: f64,
    face: Typeface,
    // Net earnings per language share one balance. Each change saves alongside its puzzle.
    earnings: [i64; 7],
    sky: RuntimeEffect,
    cached_sky: Option<(usize, drawnui::skia::Image)>,
    orbit: RuntimeEffect,
    reward: RuntimeEffect,
    save: Option<PathBuf>,
}
fn near(a: Pt, b: Pt, r: f32) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) < r
}
impl Game {
    fn new(save: Option<PathBuf>) -> Self {
        let fm = FontMgr::new();
        let font = |bytes: &[u8]| {
            fm.new_from_data(Data::new_copy(bytes), None)
                .expect("embedded font")
        };
        let face = font(include_bytes!("../fonts/Nunito.ttf"));

        let sky = RuntimeEffect::make_for_shader(include_str!("sky.sksl"), None).unwrap();
        let orbit = RuntimeEffect::make_for_shader(include_str!("orbit.sksl"), None).unwrap();
        let mut g = Self {
            lang: 1,
            choice: 0,
            os: system(),
            dict: Dict::new(),
            settings: false,
            privacy: false,
            motion: true,
            #[cfg(any(target_os = "android", target_os = "ios"))]
            insets: Default::default(),
            #[cfg(any(target_os = "android", target_os = "ios"))]
            density: 1.,
            #[cfg(target_os = "emscripten")]
            mobile: browser::is_mobile(),
            #[cfg(not(target_os = "emscripten"))]
            mobile: cfg!(any(target_os = "android", target_os = "ios")),
            focus: 0,
            level: 0,
            legacy: false,
            letters: vec![],
            words: vec![],
            found: 0,
            hints: 0,
            chain: vec![],
            drag: None,
            reveal_pending: true,
            reveal_start: None,
            placed: 0,
            placed_at: -5000.,
            layout: Layout::new(440., 780.),
            sounds: true,
            speech: -5000.,
            call: voice::Call::Peep,
            msg: String::new(),
            until: 0.,
            pending: false,
            burst: -5000.,
            face,
            earnings: [0; 7],
            sky,
            cached_sky: None,
            orbit,
            reward: RuntimeEffect::make_for_shader(include_str!("reward.sksl"), None).unwrap(),
            save,
        };
        g.restore();
        g
    }
    fn has_policy(&self) -> bool {
        cfg!(target_os = "android") || (cfg!(test) && self.mobile)
    }
    fn back_index(&self) -> usize {
        if self.has_policy() { 10 } else { 9 }
    }
    fn menu_item(&self, i: usize) -> Pt {
        let (x, y) = self.layout.option(i);
        if self.has_policy() && i >= 7 {
            (x, y - if self.layout.wide { 26.5 } else { 25. })
        } else {
            (x, y)
        }
    }
    fn load(&mut self, index: usize) {
        self.reveal_pending = true;
        self.reveal_start = None;
        self.level = index % self.levels().lines().count();
        self.legacy = false;
        self.load_row(self.levels().lines().nth(self.level).unwrap());
    }
    fn load_row(&mut self, row: &'static str) {
        let mut fields = row.split_whitespace();
        self.letters = fields.next().unwrap().chars().collect();
        self.words = fields
            .map(|s| {
                let (answer, coord) = s.split_once(':').unwrap();
                let [x, y, d] = std::array::from_fn(|i| (coord.as_bytes()[i] - b'0') as usize);
                Word {
                    answer,
                    cells: (0..answer.chars().count())
                        .map(|i| (x + d * i, y + (1 - d) * i))
                        .collect(),
                }
            })
            .collect();
        self.found = 0;
        self.hints = 0;
        self.clear();
        self.until = 0.;
        self.burst = -5000.;
        self.placed = 0;
    }
    fn gems(&self) -> i64 {
        self.earnings
            .iter()
            .fold(START_GEMS, |sum, n| sum.saturating_add(*n))
            .max(0)
    }
    fn persist(&self) {
        if let Some(p) = self.progress() {
            let _ = store::write(
                p,
                format!(
                    "{} {} {} {} {}",
                    self.level,
                    self.found,
                    self.hints,
                    self.earnings[self.lang],
                    if self.legacy { "v1" } else { "v2" }
                ),
            );
        }
    }
    fn clear(&mut self) {
        self.chain.clear();
        self.drag = None;
    }
    fn done(&self) -> bool {
        self.found.count_ones() as usize == self.words.len()
    }
    fn shown(&self, c: Cell) -> bool {
        self.words
            .iter()
            .enumerate()
            .any(|(i, w)| self.found & (1 << i) != 0 && w.cells.contains(&c))
    }
    fn hinted(&self, c: Cell) -> bool {
        self.hints & (1 << (c.0 + 7 * c.1)) != 0
    }
    // Run on every source of visible letters, including saves from older versions.
    // Only a transition into completion pays the reward.
    fn resolve_words(&mut self, submitted: Option<usize>) -> bool {
        let before = self.found;
        if self.done() {
            return false;
        }
        if let Some(i) = submitted {
            self.found |= 1 << i;
        }
        for (j, w) in self.words.iter().enumerate() {
            if w.cells.iter().all(|&c| self.shown(c) || self.hinted(c)) {
                self.found |= 1 << j;
            }
        }
        if self.done() {
            self.earnings[self.lang] += LEVEL_GEMS;
        }
        self.found != before
    }
    fn matching_word(&self) -> Option<usize> {
        if self.chain.is_empty() {
            return None;
        }
        self.words.iter().enumerate().position(|(i, w)| {
            self.found & (1 << i) == 0
                && w.answer
                    .chars()
                    .eq(self.chain.iter().map(|&n| self.letters[n]))
        })
    }
    fn place(&mut self, submitted: Option<usize>, t: f64) {
        let before = self.found;
        if self.resolve_words(submitted) {
            self.placed = self.found & !before;
            self.placed_at = t;
            if self.motion {
                self.burst = t;
            }
        }
    }
    fn hint(&mut self, t: f64) {
        if let Some(&c) = self
            .words
            .iter()
            .flat_map(|w| &w.cells)
            .find(|&&c| !self.shown(c) && !self.hinted(c))
        {
            if self.gems() < HINT_COST {
                self.say(self.tr("Out of gems"), t, voice::Call::Miss);
                return;
            }
            self.earnings[self.lang] -= HINT_COST;
            self.hints |= 1 << (c.0 + 7 * c.1);
            self.place(None, t);
            self.persist();
            self.say(self.tr("Letter revealed"), t, voice::Call::Hint)
        } else {
            self.say(self.tr("Trace revealed words"), t, voice::Call::Miss)
        }
    }
    fn pos(&self, i: usize) -> Pt {
        let a = std::f32::consts::TAU * i as f32 / self.letters.len() as f32;
        (220. + 104. * a.sin(), 581. - 104. * a.cos())
    }
    fn select_letter(&mut self, i: usize) {
        if self.sounds {
            voice::play(voice::Call::Pluck(self.chain.len()));
        }
        self.chain.push(i);
    }
    fn pick(&mut self, p: Pt) {
        if let Some(i) = (0..self.letters.len()).find(|&i| near(p, self.pos(i), 35.)) {
            let n = self.chain.len();
            if n >= 2 && self.chain[n - 2] == i {
                self.chain.pop();
            } else if !self.chain.contains(&i) {
                self.select_letter(i)
            }
        }
    }
    fn guess(&self) -> String {
        self.chain.iter().map(|&i| self.letters[i]).collect()
    }
    fn say(&mut self, msg: &str, t: f64, sound: voice::Call) {
        self.speech = t;
        self.call = if self.done() {
            voice::Call::Celebrate
        } else {
            sound
        };
        if self.sounds {
            voice::play(self.call);
        }
        self.msg = msg.into();
        self.until = t + 1250.;
    }
    fn submit(&mut self, t: f64) {
        let word = self.guess();
        self.clear();
        if let Some(i) = self.words.iter().position(|w| w.answer == word) {
            if self.found & (1 << i) != 0 {
                self.say(self.tr("Already found"), t, voice::Call::Miss);
                return;
            }
            self.place(Some(i), t);
            self.say(
                &format!("{word}  ·  {}", self.tr("Great job!")),
                t,
                voice::Call::Correct,
            );
            self.persist()
        } else if word.chars().count() > 1 {
            self.say(self.tr("Try another word"), t, voice::Call::Miss)
        }
    }
    fn start_reveal(&mut self, t: f64) {
        self.reveal_pending = false;
        self.speech = -5000.;
        self.reveal_start = (self.motion && !self.done()).then_some(t);
        if self.sounds && !self.done() {
            voice::sparkle(self.letters.len());
        }
    }
    fn reveal_age(&self, i: usize, t: f64) -> Option<f32> {
        if !self.motion || self.settings || !self.chain.is_empty() {
            return None;
        }
        self.reveal_start
            .map(|start| (t - start) as f32 - i as f32 * LETTER_INTERVAL_MS as f32)
    }
    fn reveal(&self, i: usize, t: f64) -> f32 {
        self.reveal_age(i, t)
            .map_or(1., |ms| (ms / 300.).clamp(0., 1.))
    }
    fn next(&mut self) {
        self.load(self.level + 1);
        self.persist()
    }
}
impl App for Game {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn safe_insets(&mut self, insets: drawnui::Thickness) {
        self.insets = insets;
    }
    fn frame(&mut self, f: &mut Frame) -> bool {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            self.density = f.scale;
        }
        if std::mem::take(&mut self.pending) {
            self.submit(f.time_ms)
        }
        if self.reveal_pending && !self.settings {
            self.start_reveal(f.time_ms);
        }
        self.draw(f.surface.canvas(), f.width, f.height, f.time_ms);
        // Continuous redraw drives lake and wheel only.
        (self.motion && !self.settings) || f.time_ms < self.until
    }
    fn pointer(&mut self, k: P, x: f32, y: f32, t: f64) {
        let l = self.layout;
        let screen = (x, y);
        let p = l.wheel.local(screen);
        match k {
            P::Down => {
                self.reveal_start = None;
                self.reveal_pending = false;
                if self.settings {
                    let q = l.menu.local(screen);
                    let hit =
                        |(a, b): Pt, w: f32, h: f32| (q.0 - a).abs() < w && (q.1 - b).abs() < h;
                    if self.privacy {
                        if hit(l.back(), 148., 27.) {
                            self.toggle_menu()
                        }
                    } else if let Some(i) =
                        (0..self.back_index()).find(|&i| hit(self.menu_item(i), 170., 24.))
                    {
                        self.setting(i)
                    } else if hit(l.back(), 148., 27.) {
                        self.toggle_menu()
                    }
                    return;
                }
                if near(l.header.local(screen), l.gear(), 26.) {
                    self.toggle_menu();
                    return;
                }

                self.clear();
                if self.done() {
                    if (p.0 - 220.).abs() < 116. && (p.1 - 620.).abs() < 30. {
                        self.next()
                    }
                    return;
                }
                if near(p, (47., 688.), 33.) {
                    let before = self.letters.clone();
                    let mut seed = t.to_bits();
                    for i in (1..self.letters.len()).rev() {
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        self.letters.swap(i, (seed >> 32) as usize % (i + 1));
                    }
                    if self.letters == before {
                        self.letters.rotate_left(1)
                    }
                    self.start_reveal(t);
                    self.msg = self.tr("Shuffled").into();
                    self.until = t + 1250.;
                    return;
                }
                if near(p, (53., 401.), 34.) {
                    use voice::Call::*;
                    let tap = match self.call {
                        Curious => Peep,
                        Peep => Chirp,
                        Chirp => Hop,
                        _ => Curious,
                    };
                    self.say(
                        &self
                            .tr("Tap ? for {n} gem")
                            .replace("{n}", &HINT_COST.to_string()),
                        t,
                        tap,
                    );
                    return;
                }
                if near(p, (393., 688.), 33.)
                    || ((p.0 - 393.).abs() < 34. && (p.1 - 714.).abs() < 16.)
                {
                    self.hint(t);
                    return;
                }
                self.pick(p);
                if !self.chain.is_empty() {
                    self.drag = Some(p)
                }
            }
            P::Move | P::Up if self.drag.is_some() => {
                let (x, y) = self.drag.unwrap();
                // Never adjust selection based on whether a word is valid.
                if near(p, (220., 581.), 145.) {
                    let steps = ((x - p.0).hypot(y - p.1) / 10.).ceil().clamp(1., 100.) as usize;
                    for i in 1..=steps {
                        let u = i as f32 / steps as f32;
                        self.pick((x + (p.0 - x) * u, y + (p.1 - y) * u))
                    }
                }
                self.drag = Some(p);
                if matches!(k, P::Up) {
                    self.submit(t)
                }
            }
            P::Cancel => self.clear(),
            _ => {}
        }
    }
    fn blur(&mut self) {
        self.clear()
    }
    fn key(&mut self, k: KeyKind, key: &str, text: &str, _: Modifiers, repeat: bool) -> bool {
        if repeat || self.drag.is_some() {
            return false;
        }
        if !self.settings && matches!(k, KeyKind::Char | KeyKind::Down) {
            self.reveal_start = None;
            self.reveal_pending = false;
        }
        if matches!(k, KeyKind::Char) && !self.settings && !self.done() {
            for ch in text.chars().flat_map(char::to_uppercase) {
                if let Some(i) = (0..self.letters.len())
                    .find(|&i| self.letters[i] == ch && !self.chain.contains(&i))
                {
                    self.select_letter(i)
                }
            }
            return true;
        }
        if !matches!(k, KeyKind::Down) {
            return false;
        }
        if key == "BrowserBack" && self.settings {
            self.toggle_menu();
            return true;
        }
        if key == "F2" {
            self.toggle_menu();
            return true;
        }
        if self.settings {
            if self.privacy {
                if matches!(key, "Escape" | "Enter" | "Space") {
                    self.toggle_menu();
                }
                return true;
            }
            match key {
                "Escape" => self.toggle_menu(),
                "ArrowUp" | "ArrowDown" | "Tab" => {
                    let step = if key == "ArrowUp" {
                        self.back_index()
                    } else {
                        1
                    };
                    self.focus = (self.focus + step) % (self.back_index() + 1);
                }
                "Enter" | "Space" => self.setting(self.focus),
                _ => return false,
            }
            return true;
        }
        if self.done() {
            if key == "Enter" {
                self.next()
            }
            return true;
        }
        match key {
            "Enter" => self.pending = true,
            "Escape" => self.clear(),
            "Backspace" => {
                self.chain.pop();
            }
            _ => return false,
        }
        true
    }
}
/// Folder for saves and settings on each desktop and phone platform.
#[cfg(not(any(target_os = "emscripten", target_os = "android")))]
fn save_dir() -> Option<PathBuf> {
    use std::env::var_os;
    let home = || var_os("HOME").map(PathBuf::from);
    if cfg!(windows) {
        var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "ios") {
        // Each iOS app has its own container; Documents is backed up.
        home().map(|h| h.join("Documents"))
    } else if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library/Application Support/Totipu"))
    } else {
        var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| home().map(|h| h.join(".local/share")))
            .map(|d| d.join("Totipu"))
    }
}
#[cfg(not(any(target_os = "emscripten", target_os = "android")))]
fn save_path(dir: PathBuf) -> PathBuf {
    let _ = fs::create_dir_all(&dir);
    let base = dir.join("Totipu-v1.save");
    let old = dir.join("Starspell-v1.save");
    for ext in [
        "settings", "save", "es.save", "fr.save", "pt.save", "sr.save", "ru.save",
    ] {
        let target = base.with_extension(ext);
        if let Ok(data) = fs::read(old.with_extension(ext)) {
            if let Ok(mut file) = fs::File::create_new(target) {
                use std::io::Write;
                let _ = file.write_all(&data);
            }
        }
    }
    base
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: drawnui::AndroidApp) {
    let folder = app.internal_data_path();
    if let Some(path) = &folder {
        let _ = std::fs::create_dir_all(path);
    }
    drawnui::set_android_app(app);
    ANDROID_SAVE.with(|path| path.replace(folder.map(|dir| dir.join("Totipu-v1.save"))));
    voice::open();
    drawnui::run_sized("TOTIPU", 440., 780., || {
        Box::new(Game::new(ANDROID_SAVE.with(|path| path.borrow().clone())))
    });
}
#[cfg(target_os = "android")]
thread_local! {
    static ANDROID_SAVE: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

#[cfg(not(target_os = "android"))]
fn main() {
    // Keep both licenses in standalone binary as well as source distribution.
    std::hint::black_box((
        include_str!("../fonts/lobster-OFL.txt"),
        include_str!("../fonts/nunito-OFL.txt"),
    ));
    #[cfg(not(target_os = "emscripten"))]
    if let Some(dir) = std::env::var_os("TOTIPU_ART_DIR") {
        art::web_assets(&PathBuf::from(dir));
        return;
    }
    voice::open();
    drawnui::run_sized("TOTIPU", 440., 780., || {
        #[cfg(target_os = "emscripten")]
        return Box::new(Game::new(Some("Totipu-v1.save".into())));
        #[cfg(not(target_os = "emscripten"))]
        Box::new(Game::new(save_dir().map(save_path)))
    });
}

#[cfg(test)]
mod tests;
