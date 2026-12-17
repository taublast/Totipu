use super::*;
use std::collections::HashMap;
pub const LANGS: [(&str, &str); 7] = [
    ("auto", ""),
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("pt", "Português"),
    ("sr", "Srpski"),
    ("ru", "Русский"),
];
#[cfg(not(target_os = "emscripten"))]
pub fn system() -> usize {
    let locale = sys_locale::get_locale().unwrap_or_default();
    LANGS
        .iter()
        .position(|(id, _)| locale.split(['-', '_']).next() == Some(id))
        .filter(|&i| i > 0)
        .unwrap_or(1)
}
pub fn row(i: usize) -> f32 {
    152. + i as f32 * 51. + if i >= 7 { 46. } else { 0. }
}
// Pre-v2 saves use positional word and tile masks. Finish started boards on
// their original layout, then switch to current progression at next level.
fn old_board(lang: usize, level: usize) -> Option<&'static str> {
    let prefix = format!("{lang} {level} ");
    include_str!("legacy.txt")
        .lines()
        .find_map(|row| row.strip_prefix(&prefix))
}
impl Game {
    pub fn tr(&self, key: &'static str) -> &'static str {
        self.dict.get(key).copied().unwrap_or(key)
    }
    pub fn levels(&self) -> &'static str {
        match self.lang {
            2 => include_str!("es.txt"),
            3 => include_str!("fr.txt"),
            4 => include_str!("pt.txt"),
            5 => include_str!("sr.txt"),
            6 => include_str!("ru.txt"),
            _ => LEVELS,
        }
    }
    pub fn progress(&self) -> Option<PathBuf> {
        self.progress_for(self.lang)
    }
    fn progress_for(&self, lang: usize) -> Option<PathBuf> {
        self.save.as_ref().map(|p| {
            if lang == 1 {
                p.clone()
            } else {
                p.with_extension(format!("{}.save", LANGS[lang].0))
            }
        })
    }
    pub fn restore(&mut self) {
        // Old saves lack a ledger. Credit completed levels in current run once via fallback.
        for lang in 1..LANGS.len() {
            let Some(data) = self
                .progress_for(lang)
                .and_then(|p| store::read_to_string(p).ok())
            else {
                continue;
            };
            let mut fields = data.split_whitespace();
            let level = fields
                .next()
                .and_then(|n| n.parse::<usize>().ok())
                .unwrap_or(0);
            let found = fields
                .next()
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(0);
            let _hints = fields.next();
            self.lang = lang;
            let count = old_board(lang, level)
                .or_else(|| self.levels().lines().nth(level))
                .map(|s| s.split_whitespace().count() - 1);
            let prior = count.map_or(0, |n| level + usize::from(found == (1 << n) - 1));
            self.earnings[lang] = fields
                .next()
                .and_then(|n| n.parse::<i64>().ok())
                .filter(|n| n.unsigned_abs() < 1_000_000_000)
                .unwrap_or(prior as i64 * LEVEL_GEMS);
        }
        let prefs = self
            .save
            .as_ref()
            .and_then(|p| store::read_to_string(p.with_extension("settings")).ok())
            .unwrap_or_default();
        let mut items = prefs.split_whitespace();
        let code = items.next().unwrap_or("auto");
        self.motion = items.next() != Some("false");
        // Keep sound in its original slot for older saves and clients.
        let _ = items.next();
        self.sounds = items.next() != Some("false");
        self.switch(LANGS.iter().position(|l| l.0 == code).unwrap_or(0));
    }
    pub fn switch(&mut self, i: usize) {
        self.choice = i;
        self.focus = i;
        self.lang = if i == 0 { self.os } else { i };
        self.dict = serde_json::from_str(match self.lang {
            2 => include_str!("es.json"),
            3 => include_str!("fr.json"),
            4 => include_str!("pt.json"),
            5 => include_str!("sr.json"),
            6 => include_str!("ru.json"),
            _ => "{}",
        })
        .expect("embedded translation table");
        let data = self
            .progress()
            .and_then(|p| store::read_to_string(p).ok())
            .unwrap_or_default();
        let mut fields = data.split_whitespace();
        self.load(fields.next().and_then(|s| s.parse().ok()).unwrap_or(0));
        let found: u32 = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let hints = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        if (found != 0 || hints != 0) && fields.nth(1) != Some("v2") {
            if let Some(row) = old_board(self.lang, self.level) {
                self.load_row(row);
                self.legacy = true;
            }
        }
        self.found = found & ((1 << self.words.len()) - 1);
        self.hints = hints;
        if self.resolve_words(None) {
            self.persist();
        }
    }
    pub fn setting(&mut self, i: usize) {
        self.focus = i;
        match i {
            0..=6 => self.switch(i),
            7 => self.motion = !self.motion,
            8 => {
                self.sounds = !self.sounds;
                if self.sounds {
                    voice::play(voice::Call::Hint)
                }
            }
            9 if self.has_policy() => {
                self.privacy = true;
                return;
            }
            _ => {
                self.settings = false;
                return;
            }
        }
        if let Some(p) = &self.save {
            let _ = store::write(
                p.with_extension("settings"),
                format!(
                    "{} {} true {}",
                    LANGS[self.choice].0, self.motion, self.sounds
                ),
            );
        }
    }
    pub fn toggle_menu(&mut self) {
        self.privacy = false;
        self.clear();
        self.pending = false;
        self.until = 0.;
        self.burst = -5000.;
        self.placed = 0;
        self.focus = self.choice;
        self.settings = !self.settings;
    }
}
pub type Dict = HashMap<&'static str, &'static str>;
