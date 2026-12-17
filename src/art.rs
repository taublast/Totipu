use super::*;
use drawnui::skia::{
    Canvas, Color, Color4f, Font, Paint, PaintCap, PaintStyle, Rect, TileMode, gradient,
};
const WHITE: u32 = 0xfffdfaff;
const GOLD: u32 = 0xffffda87;
const PINK: u32 = 0xffe53278;
const NIGHT: u32 = 0xff0c1034;
fn paint(col: u32) -> Paint {
    let mut p = Paint::default();
    p.set_color(Color::from(col)).set_anti_alias(true);
    p
}
fn grad(y: f32, h: f32, colors: &[u32]) -> Paint {
    let v: Vec<_> = colors
        .iter()
        .copied()
        .map(|col| Color4f::from(Color::from(col)))
        .collect();
    let mut p = paint(WHITE);
    p.set_shader(gradient::shaders::linear_gradient(
        ((0., y), (0., y + h)),
        &gradient::Gradient::new(
            gradient::Colors::new(&v, None, TileMode::Clamp, None),
            gradient::Interpolation::default(),
        ),
        None,
    ));
    p
}
fn disk(c: &Canvas, p: Pt, r: f32, col: u32) {
    c.draw_circle(p, r, &paint(col));
}
fn ring(c: &Canvas, p: Pt, r: f32, w: f32, col: u32) {
    c.draw_circle(
        p,
        r,
        paint(col).set_style(PaintStyle::Stroke).set_stroke_width(w),
    );
}
fn line(c: &Canvas, a: Pt, b: Pt, w: f32, col: u32) {
    c.draw_line(
        a,
        b,
        paint(col)
            .set_stroke_cap(PaintCap::Round)
            .set_stroke_width(w),
    );
}
fn pill(c: &Canvas, x: f32, y: f32, w: f32, h: f32, r: f32, col: u32) {
    c.draw_round_rect(
        Rect::from_xywh(x - w / 2., y - h / 2., w, h),
        r,
        r,
        &paint(col),
    );
}
fn star(c: &Canvas, x: f32, y: f32, r: f32, col: u32) {
    let mut path = drawnui::skia::PathBuilder::new();
    path.move_to((x, y - r));
    for (u, v) in [(r, 0.), (0., r), (-r, 0.), (0., -r)] {
        path.quad_to((x, y), (x + u, y + v));
    }
    c.draw_path(&path.detach(), &paint(col));
}
fn effect(c: &Canvas, shader: &RuntimeEffect, area: Rect, time: f32, value: f32) {
    let mut bytes = [0u8; 8];
    bytes[..4].copy_from_slice(&time.to_ne_bytes());
    bytes[4..].copy_from_slice(&value.to_ne_bytes());
    let mut p = paint(WHITE);
    p.set_shader(
        shader
            .make_shader(Data::new_copy(&bytes), &[], None)
            .unwrap(),
    );
    c.draw_rect(area, &p);
}
fn jewel(c: &Canvas, x: f32, y: f32, size: f32, r: f32, active: bool, hint: bool) {
    let (edge, top, bottom) = if active {
        (0xff872051, 0xffff7190, 0xffd81e69)
    } else if hint {
        (0xffb4723c, 0xfffff6bd, 0xffffba50)
    } else {
        (0xff8594ce, 0xffffffff, 0xffdfecff)
    };
    pill(c, x, y + 4., size + 2., size + 2., r + 1., 0x60100a42);
    pill(c, x, y + 2., size, size, r, edge);
    pill(
        c,
        x,
        y - 1.,
        size,
        size,
        r,
        if active { 0xffffb9c1 } else { WHITE },
    );
    let a = size / 2.;
    c.draw_round_rect(
        Rect::from_xywh(x - a + 1., y - a + 1., size - 2., size - 3.),
        r - 1.,
        r - 1.,
        &grad(y - a, size, &[top, bottom]),
    );
}
impl Game {
    pub fn draw(&mut self, c: &Canvas, w: f32, h: f32, t: f64) {
        c.clear(Color::from(NIGHT));
        c.save();
        let s = (w / 440.).min(h / 780.).max(0.001);
        self.scale = s;
        self.offset = ((w - s * 440.) / 2., (h - s * 780.) / 2.);
        c.translate(self.offset);
        c.scale((s, s));
        c.clip_rect(Rect::from_wh(440., 780.), None, false);
        // Separate clocks at lake horizon. Upper scene never follows idle time.
        let sky_phase = 2.0_f32;
        let animate = self.motion && !self.settings;
        let time = if animate {
            (t / 1000.) as f32
        } else {
            sky_phase
        };
        let theme = self.level / 10;
        let bounds = Rect::from_wh(440., 429.);
        if c.recording_context().is_some() {
            effect(c, &self.sky, bounds, sky_phase, theme as f32);
        } else {
            // Keep software rendering responsive on machines without GPU acceleration.
            if self
                .cached_sky
                .as_ref()
                .is_none_or(|(key, _)| *key != theme)
            {
                let mut layer = drawnui::skia::surfaces::raster_n32_premul((440, 429)).unwrap();
                effect(layer.canvas(), &self.sky, bounds, sky_phase, theme as f32);
                self.cached_sky = Some((theme, layer.image_snapshot()));
            }
            c.draw_image(&self.cached_sky.as_ref().unwrap().1, (0., 0.), None);
        }
        effect(
            c,
            &self.sky,
            Rect::from_xywh(0., 429., 440., 351.),
            time,
            theme as f32,
        );
        let elapsed = t - self.burst;
        let duration = if self.done() { 1350. } else { 620. };
        if animate && (0.0..duration).contains(&elapsed) {
            effect(
                c,
                &self.reward,
                Rect::from_xywh(0., 60., 440., 330.),
                (elapsed / duration) as f32,
                if self.done() { 1. } else { 0. },
            );
        }
        for (x, y, r) in [
            (61., 119., 6.),
            (318., 81., 4.),
            (26., 227., 5.),
            (400., 204., 7.),
            (119., 92., 4.),
            (414., 73., 4.),
            (81., 191., 3.),
        ] {
            star(
                c,
                x,
                y,
                r * (1. + 0.24 * (sky_phase * 1.5 + x).sin()),
                WHITE,
            );
        }

        let label = |txt: &str, x: f32, y: f32, size: f32, col: u32| {
            let font = Font::from_typeface(
                if txt == "Starspell" {
                    self.logo.clone()
                } else {
                    self.face.clone()
                },
                size,
            );
            let (_, b) = font.measure_str(txt, None);
            c.draw_str(
                txt,
                (x - b.center_x(), y - b.center_y()),
                &font,
                &paint(col),
            );
        };
        // Use one center for face and glyph bounds. Shadows never affect alignment.
        let button = |y: f32, w: f32, h: f32, fill: u32, text: &str, size: f32| {
            pill(c, 220., y, w, h, h / 2., fill);
            label(text, 220., y, size, WHITE);
        };
        if self.settings {
            pill(c, 220., 388., 388., 710., 30., 0xee0d1036);
            label(self.tr("Settings"), 220., 73., 27., WHITE);
            label(self.tr("Language"), 220., 113., 16., GOLD);
            for i in 0..9 {
                let y = row(i);
                if self.focus == i {
                    pill(c, 220., y, 342., 48., 16., GOLD)
                }
                pill(
                    c,
                    220.,
                    y,
                    338.,
                    44.,
                    14.,
                    if self.choice == i {
                        0xff9c265e
                    } else {
                        0xff232a56
                    },
                );
                let title = match i {
                    0 => format!("{} ({})", self.tr("System"), LANGS[self.os].1),
                    7 => self.tr("Animations").into(),
                    8 => self.tr("Keyboard tips").into(),
                    _ => LANGS[i].1.to_string(),
                };
                label(&title, 197., y, 17., WHITE);
                if i < 7 {
                    ring(c, (357., y), 9., 2., WHITE);
                    if self.choice == i {
                        disk(c, (357., y), 5., GOLD)
                    }
                } else {
                    let on = if i == 7 { self.motion } else { self.tips };
                    pill(
                        c,
                        352.,
                        y,
                        44.,
                        24.,
                        12.,
                        if on { PINK } else { 0xff675e82 },
                    );
                    disk(c, (if on { 362. } else { 342. }, y), 9., WHITE);
                }
            }
            if self.focus == 9 {
                pill(c, 220., 692., 300., 58., 29., GOLD)
            }
            button(692., 296., 54., PINK, self.tr("Back to game"), 20.);
            c.restore();
            return;
        }
        disk(c, (399., 39.), 20., 0xff28325a);
        for (y, x) in [(32., 395.), (39., 403.), (46., 396.)] {
            line(c, (389., y), (409., y), 2., WHITE);
            disk(c, (x, y), 3., GOLD);
        }
        star(c, 32., 40., 16., GOLD);
        star(c, 43., 25., 6., WHITE);
        label("Starspell", 115., 41., 35., 0xff412556);
        label("Starspell", 115., 38., 35., 0xffffedb8);
        pill(c, 286., 39., 162., 36., 18., 0x604b6dab);
        label(
            &format!(
                "{}  {} / {}",
                self.tr("LEVEL"),
                self.level + 1,
                self.levels().lines().count()
            ),
            286.,
            39.,
            14.,
            WHITE,
        );
        let n = self.words.len() as f32;
        pill(c, 220., 79., n * 31. + 12., 17., 8.5, 0xbc091332);
        for i in 0..self.words.len() {
            pill(
                c,
                220. + (i as f32 - (n - 1.) / 2.) * 31.,
                79.,
                25.,
                5.,
                3.,
                if self.found & (1 << i) != 0 {
                    GOLD
                } else {
                    0x91becff4
                },
            )
        }
        let cells = || {
            self.words
                .iter()
                .flat_map(|w| w.cells.iter().copied().zip(w.answer.chars()))
        };
        let cols = 1. + cells().map(|((x, _), _)| x).max().unwrap() as f32;
        let rows = 1. + cells().map(|((_, y), _)| y).max().unwrap() as f32;
        let a = (270. / rows).min(335. / cols).min(57.);
        let mut seen = 0u64;
        for (cell, ch) in cells() {
            let bit = 1u64 << (cell.0 + 7 * cell.1);
            if seen & bit != 0 {
                continue;
            }
            seen |= bit;
            let x = 220. + (cell.0 as f32 - (cols - 1.) / 2.) * a;
            let y = 234. + (cell.1 as f32 - (rows - 1.) / 2.) * a;
            let found = self.shown(cell);
            let hint = self.hinted(cell);
            jewel(c, x, y, a - 5., a * 0.21, found, hint);
            if found || hint {
                label(
                    &ch.to_string(),
                    x,
                    y - 1.,
                    a * 0.56,
                    if found { WHITE } else { NIGHT },
                )
            }
        }
        if self.done() {
            star(c, 220., 492., 37., GOLD);
            let last = self.level + 1 == self.levels().lines().count();
            label(
                if last {
                    self.tr("All stars found!")
                } else {
                    self.tr("Level complete!")
                },
                220.,
                553.,
                28.,
                WHITE,
            );
            pill(c, 220., 624., 232., 58., 29., 0xff9d195d);
            button(
                620.,
                232.,
                58.,
                PINK,
                if last {
                    self.tr("Play again")
                } else {
                    self.tr("Next level")
                },
                20.,
            );
        } else {
            let word = self.guess();
            let msg = if !word.is_empty() {
                &word
            } else if t < self.until {
                &self.msg
            } else {
                self.tr("Drag across letters")
            };
            button(
                401.,
                294.,
                40.,
                if word.is_empty() { 0xdd121536 } else { PINK },
                msg,
                if word.is_empty() { 17. } else { 23. },
            );
            let center = (220., 581.);
            effect(
                c,
                &self.orbit,
                Rect::from_xywh(52., 429., 336., 320.),
                time,
                self.chain.len() as f32 / 5.
                    + if self.motion {
                        1.5 * (1. - ((t - self.burst) / 900.) as f32).clamp(0., 1.)
                    } else {
                        0.
                    },
            );
            ring(c, center, 104., 1.5, 0x55ffe0ab);
            for i in 0..36 {
                let a = i as f32 * std::f32::consts::TAU / 36.;
                let at = |r: f32| (220. + r * a.cos(), 581. + r * a.sin());
                if i % 9 == 0 {
                    continue;
                }
                if i % 3 == 0 {
                    line(c, at(130.), at(135.), 1.5, GOLD)
                } else {
                    disk(c, at(134.), 1., 0x90fff3cb);
                }
            }
            for i in 0..4 {
                let a = time * 0.35 + i as f32 * std::f32::consts::FRAC_PI_2;
                star(c, 220. + 144. * a.cos(), 581. + 144. * a.sin(), 7., WHITE);
            }
            star(c, 220., 581., 25., GOLD);
            star(c, 220., 581., 14., WHITE);
            for (j, &i) in self.chain.iter().enumerate() {
                let b = self.chain.get(j + 1).map(|&n| self.pos(n)).or(self.drag);
                if let Some(end) = b {
                    line(c, self.pos(i), end, 22., 0x55ff4582);
                    line(c, self.pos(i), end, 12., PINK);
                    line(c, self.pos(i), end, 4., 0xffffd5af)
                }
            }
            for (i, ch) in self.letters.iter().enumerate() {
                let p = self.pos(i);
                let active = self.chain.contains(&i);
                jewel(c, p.0, p.1, 66., 33., active, false);
                label(
                    &ch.to_string(),
                    p.0,
                    p.1 - 1.,
                    34.,
                    if active { WHITE } else { NIGHT },
                )
            }
            for (x, name, icon) in [(47., self.tr("Shuffle"), "↻"), (393., self.tr("Hint"), "?")]
            {
                disk(c, (x, 688.), 26., 0xff233363);
                ring(c, (x, 688.), 26., 1.5, 0xbb88ceff);
                if x < 100. {
                    for sign in [-1., 1.] {
                        let y = 688. + sign * 7.;
                        line(c, (x - 11., y), (x - 7., y), 2.8, GOLD);
                        line(c, (x - 7., y), (x + 5., 1376. - y), 2.8, GOLD);
                        line(c, (x + 5., y), (x + 12., y), 2.8, GOLD);
                        for dy in [-4., 4.] {
                            line(c, (x + 8., y + dy), (x + 12., y), 2.8, GOLD);
                        }
                    }
                } else {
                    label(icon, x, 688., 27., GOLD)
                }
                label(name, x, 732., 14., WHITE)
            }
            if self.tips {
                label(
                    self.tr("Or type and press Enter"),
                    220.,
                    754.,
                    14.,
                    0xffc6cdef,
                );
            }
        }
        let f = ((t - self.burst) / 1350.) as f32;
        if self.motion && self.done() && (0.0..1.0).contains(&f) {
            for i in 0..36 {
                let a = i as f32 * 2.4;
                let r = f * 390.;
                star(
                    c,
                    220. + a.cos() * r,
                    230. + a.sin() * r + f * f * 210.,
                    8. * (1. - f),
                    [GOLD, WHITE, PINK][i % 3],
                )
            }
        }
        c.restore();
    }
}
