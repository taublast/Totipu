use super::*;
#[cfg(test)]
include!("play_store.rs");
#[path = "scenery.rs"]
mod scenery;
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
        if w <= 0. || h <= 0. {
            c.restore();
            return;
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let l = Layout::new(w, h);
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let l = Layout::inset(w, h, self.insets, self.density);
        if self.layout != l && self.drag.is_some() {
            self.clear();
        }
        self.layout = l;
        c.save();
        c.scale((w / 440., l.horizon / 429.));
        // Upper scene never follows idle time.
        let sky_phase = 2.0_f32;
        let animate = self.motion && !self.settings;
        let time = if animate {
            (t / 1000.) as f32
        } else {
            sky_phase
        };
        // Each entry covers five consecutive levels. IDs select matching sky and ground.
        const AREAS: [usize; 10] = [1, 6, 2, 3, 4, 5, 0, 7, 8, 9];
        let theme = AREAS[(self.level / 5) % AREAS.len()];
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
        scenery::hills(c, theme);
        c.restore();
        c.save();
        c.translate((0., l.horizon));
        c.scale((w / 440., (h - l.horizon) / 351.));
        c.translate((0., -429.));
        // Keep scenery behind crossword still when panels sit side by side.
        let lake = Rect::from_xywh(0., 429., 440., 351.);
        if l.wide {
            c.save();
            c.clip_rect(Rect::from_xywh(0., 429., 220., 351.), None, false);
            effect(c, &self.sky, lake, sky_phase, theme as f32);
            if matches!(theme, 1 | 5 | 6) {
                scenery::meadow(c, theme, sky_phase);
            }
            c.restore();
            c.clip_rect(Rect::from_xywh(220., 429., 220., 351.), None, false);
        }
        effect(c, &self.sky, lake, time, theme as f32);
        if matches!(theme, 1 | 5 | 6) {
            // Wide mode clips animation to wheel side, just like water.
            scenery::meadow(c, theme, time);
        }
        c.restore();
        // Moon stays round regardless of viewport shape.
        let moon = if l.wide {
            (w * 0.94, l.horizon * 0.42)
        } else {
            (w * 0.88, l.horizon * 0.28)
        };
        let radius = 22. * l.header.scale;
        c.save();
        for i in 1..9 {
            disk(c, moon, radius * (1. + i as f32 / 7.), 0x08ffcd84);
        }
        if theme == 9 {
            disk(c, moon, radius * 1.28, 0xffef99cd);
            c.save();
            c.translate(moon);
            c.rotate(-22., None);
            c.draw_oval(
                Rect::from_xywh(-radius * 2., -radius * 0.4, radius * 4., radius * 0.8),
                paint(GOLD)
                    .set_style(PaintStyle::Stroke)
                    .set_stroke_width(radius * 0.14),
            );
            c.restore();
        } else {
            if !matches!(theme, 2 | 3 | 4 | 6) {
                c.clip_path(
                    &drawnui::skia::Path::circle(
                        (moon.0 + radius * 0.38, moon.1 - radius * 0.32),
                        radius * 0.93,
                        None,
                    ),
                    drawnui::skia::ClipOp::Difference,
                    true,
                );
            }
            disk(c, moon, radius, if theme == 4 { WHITE } else { 0xffffebb7 });
        }
        c.restore();
        l.board.apply(c);
        let elapsed = t - self.burst;
        let duration = if self.done() { 1350. } else { 620. };
        if animate && (0.0..duration).contains(&elapsed) {
            effect(
                c,
                &self.reward,
                // Cover the complete radial falloff in reward.sksl, including landscape margins.
                Rect::from_xywh(220. - 420., 234. - 420., 840., 840.),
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

        c.restore();
        let label = |txt: &str, x: f32, y: f32, size: f32, col: u32| {
            let font = Font::from_typeface(self.face.clone(), size);
            let (_, b) = font.measure_str(txt, None);
            c.draw_str(
                txt,
                (x - b.center_x(), y - b.center_y()),
                &font,
                &paint(col),
            );
        };
        // Lower button captions by one logical pixel for optical alignment.
        let button = |y: f32, w: f32, h: f32, fill: u32, text: &str, size: f32| {
            pill(c, 220., y, w, h, h / 2., fill);
            label(text, 220., y + 1., size, WHITE);
        };
        if self.settings {
            l.menu.apply(c);
            let (mw, mh, title_y) = if l.wide {
                (756., 454., 207.)
            } else {
                (388., 710., 73.)
            };
            pill(c, 220., 388., mw, mh, 30., 0xee0d1036);
            let mut policy = if self.has_policy() {
                [
                    include_str!("../android/privacy/en.txt"),
                    include_str!("../android/privacy/es.txt"),
                    include_str!("../android/privacy/fr.txt"),
                    include_str!("../android/privacy/pt.txt"),
                    include_str!("../android/privacy/sr.txt"),
                    include_str!("../android/privacy/ru.txt"),
                ][self.lang - 1]
                    .lines()
            } else {
                "".lines()
            };
            let policy_title = policy.next().unwrap_or_default();
            if self.privacy {
                label(policy_title, 220., title_y, 23., GOLD);
                let font = Font::from_typeface(self.face.clone(), 16.);
                let width = mw - 52.;
                let mut lines = Vec::new();
                for paragraph in policy {
                    let mut line = String::new();
                    for word in paragraph.split_whitespace() {
                        let joined = format!("{line} {word}");
                        if font.measure_str(joined.as_str(), None).0 > width {
                            lines.push(line);
                            line = word.into();
                        } else {
                            line = joined.trim_start().into();
                        }
                    }
                    lines.push(line);
                    lines.push(String::new());
                }
                let step = ((l.back().1 - title_y - 60.) / lines.len() as f32).min(23.);
                debug_assert!(step >= 17.);
                for (i, line) in lines.iter().enumerate() {
                    c.draw_str(
                        line,
                        (220. - width / 2., title_y + 42. + step * i as f32),
                        &font,
                        &paint(WHITE),
                    );
                }
                button(l.back().1, 296., 54., PINK, self.tr("Back to game"), 20.);
                c.restore();
                c.restore();
                return;
            }
            label(self.tr("Settings"), 220., title_y, 27., WHITE);
            label(self.tr("Language"), 220., title_y + 37., 16., GOLD);
            for i in 0..self.back_index() {
                let (x, y) = self.menu_item(i);
                c.save();
                c.translate((x - 220., 0.));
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
                    8 => self.tr("Sounds").into(),
                    9 => policy_title.into(),
                    _ => LANGS[i].1.to_string(),
                };
                label(&title, 197., y, 17., WHITE);
                if i == 9 {
                    label("i", 352., y, 17., GOLD);
                    ring(c, (352., y), 12., 1.5, GOLD);
                } else if i < 7 {
                    ring(c, (357., y), 9., 2., WHITE);
                    if self.choice == i {
                        disk(c, (357., y), 5., GOLD)
                    }
                } else {
                    let on = if i == 7 { self.motion } else { self.sounds };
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
                c.restore();
            }
            let (_, y) = l.back();
            if self.focus == self.back_index() {
                pill(c, 220., y, 300., 58., 29., GOLD)
            }
            button(y, 296., 54., PINK, self.tr("Back to game"), 20.);
            c.restore();
            c.restore();
            return;
        }
        l.header.apply(c);
        c.save();
        c.translate((l.edge, 0.));
        disk(c, (399., 39.), 20., 0xff28325a);
        for (y, x) in [(32., 395.), (39., 403.), (46., 396.)] {
            line(c, (389., y), (409., y), 2., WHITE);
            disk(c, (x, y), 3., GOLD);
        }
        c.restore();
        c.save();
        c.translate((-l.edge, 0.));
        let balance = self.gems().to_string();
        let width = (balance.len() as f32 * 13. + 60.).clamp(104., 167.);
        pill(c, 24. + width / 2., 39., width, 36., 18., 0xff394572);
        pill(c, 24. + width / 2., 39., width - 3., 33., 16.5, 0xff151c43);
        gem(c, 45., 39., 14.);
        label(
            &balance,
            24. + (width + 34.) / 2.,
            39.,
            if balance.len() > 8 { 14. } else { 20. },
            WHITE,
        );
        c.restore();
        c.save();
        c.translate((l.edge, 0.));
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
        c.restore();
        c.restore();
        l.board.apply(c);

        let age = (t - self.placed_at) as f32;
        let happy = self.placed != 0 && (0.0..1000.).contains(&age);
        let cells = || {
            self.words
                .iter()
                .flat_map(|w| w.cells.iter().copied().zip(w.answer.chars()))
        };
        let cols = 1. + cells().map(|((x, _), _)| x).max().unwrap() as f32;
        let rows = 1. + cells().map(|((_, y), _)| y).max().unwrap() as f32;
        let a = (270. / rows).min(335. / cols).min(57.);
        let cell_center = |(cx, cy): Cell| {
            (
                220. + (cx as f32 - (cols - 1.) / 2.) * a,
                234. + (cy as f32 - (rows - 1.) / 2.) * a,
            )
        };
        let hovered = self.drag.map(|p| l.board.local(l.wheel.screen(p)));
        // Only touching a matching slot can reveal that the selection fits.
        let target = hovered.and_then(|p| {
            self.matching_word().filter(|&i| {
                self.words[i].cells.iter().any(|&cell| {
                    let q = cell_center(cell);
                    (p.0 - q.0).abs() <= a * 0.5 && (p.1 - q.1).abs() <= a * 0.5
                })
            })
        });
        let over_target = target.is_some();
        let outside = self.drag.is_some_and(|p| !near(p, (220., 581.), 145.));
        if outside {
            // Draw beneath grid and prompt. The wheel redraws its own clipped segment
            // above the orbit shader, so the two halves meet across both layouts.
            if let Some(p) = self.drag {
                c.save();
                let origin = l.board.local(l.wheel.origin);
                c.translate(origin);
                let scale = l.wheel.scale / l.board.scale;
                c.scale((scale, scale));
                c.clip_rect(
                    Rect::from_xywh(52., 429., 336., 320.),
                    drawnui::skia::ClipOp::Difference,
                    false,
                );
                trail(c, self.pos(*self.chain.last().unwrap()), p, over_target);
                c.restore();
            }
        }
        if let Some(i) = target {
            let path = &self.words[i].cells;
            let start = cell_center(path[0]);
            let end = cell_center(*path.last().unwrap());
            let width = (end.0 - start.0).abs() + a;
            let height = (end.1 - start.1).abs() + a;
            for (pad, col) in [(13., 0x4429ffef), (6., 0x9932eadf), (1., MINT)] {
                pill(
                    c,
                    (start.0 + end.0) * 0.5,
                    (start.1 + end.1) * 0.5,
                    width + pad,
                    height + pad,
                    0.21 * a + pad / 2.,
                    col,
                );
            }
        }
        let mut seen = 0u64;
        for (cell, ch) in cells() {
            let bit = 1u64 << (cell.0 + 7 * cell.1);
            if seen & bit != 0 {
                continue;
            }
            seen |= bit;
            let (x, y) = cell_center(cell);
            let highlighted = target.is_some_and(|i| self.words[i].cells.contains(&cell));
            let landing = if happy && animate {
                self.words
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| self.placed & (1 << i) != 0)
                    .filter_map(|(_, w)| w.cells.iter().position(|&at| at == cell))
                    .min()
                    .map(|n| age - 62. * n as f32)
            } else {
                None
            };
            let found = self.shown(cell);
            let hint = self.hinted(cell);
            c.save();
            if let Some(ms) = landing {
                let u = (ms / 290.).clamp(0., 1.);
                let scale = 1. - 0.21 * (1. - u) + 0.19 * (u * std::f32::consts::PI).sin();
                c.translate((x, y - 7. * (1. - u)));
                c.scale((scale, scale));
                c.translate((-x, -y));
            }
            if highlighted && !found {
                pill(c, x, y, a - 5., a - 5., a * 0.19, 0xff117e94);
                pill(c, x, y - 1., a - 6., a - 7., a * 0.18, 0xffadfff2);
            } else {
                jewel(c, x, y, a - 5., a * 0.21, found, hint);
            }
            if found || hint || highlighted {
                label(
                    &ch.to_string(),
                    x,
                    y - 1.,
                    a * 0.56,
                    if found {
                        WHITE
                    } else if highlighted {
                        0xff075467
                    } else {
                        NIGHT
                    },
                )
            }
            c.restore();
            if let Some(ms) = landing {
                if (0.0..410.).contains(&ms) {
                    let u = ms / 410.;
                    for (dx, dy) in [(-0.45, -0.44), (0.44, 0.41), (0.38, -0.47)] {
                        star(
                            c,
                            x + dx * a * (0.78 + u),
                            y + dy * a * (0.78 + u),
                            9. * (1. - u),
                            GOLD,
                        );
                    }
                }
            }
        }
        c.restore();
        l.wheel.apply(c);
        let talk = if self.motion && self.sounds {
            self.call.mouth((t - self.speech) as f32)
        } else {
            0.
        };
        if self.done() {
            cheer(c, (220., 479.), 1.65, talk, true, animate, age);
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
            pill(c, 220., 691., 104., 40., 20., 0xee171b49);
            gem(c, 199., 691., 15.);
            label(&format!("+{LEVEL_GEMS}"), 239., 691., 22., GOLD);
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
            // One outline keeps translucent fill even where speech tail meets bubble.
            let mut bubble = drawnui::skia::PathBuilder::new();
            bubble
                .move_to((113., 381.))
                .line_to((367., 381.))
                .cubic_to((378., 381.), (387., 390.), (387., 401.))
                .cubic_to((387., 412.), (378., 421.), (367., 421.))
                .line_to((113., 421.))
                .cubic_to((109., 421.), (105., 420.), (102., 417.7))
                .quad_to((98., 420.), (93., 420.))
                .quad_to((97., 416.), (97., 413.))
                .cubic_to((87., 400.), (96., 381.), (113., 381.))
                .close();
            c.draw_path(
                &bubble.detach(),
                &paint(if word.is_empty() { 0xdd121536 } else { PINK }),
            );
            label(
                msg,
                240.,
                401.,
                if word.is_empty() { 17. } else { 23. },
                WHITE,
            );
            cheer(c, (53., 401.), 0.92, talk, happy, animate, age);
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
                let next = self.chain.get(j + 1);
                if next.is_none() && outside {
                    if let Some(p) = self.drag {
                        c.save();
                        c.clip_rect(Rect::from_xywh(52., 429., 336., 320.), None, false);
                        trail(c, self.pos(i), p, over_target);
                        c.restore();
                    }
                    continue;
                }
                let b = next.map(|&n| self.pos(n)).or(self.drag);
                if let Some(end) = b {
                    line(c, self.pos(i), end, 22., 0x55ff4582);
                    line(c, self.pos(i), end, 12., PINK);
                    line(c, self.pos(i), end, 4., 0xffffd5af)
                }
            }
            for (i, ch) in self.letters.iter().enumerate() {
                let p = self.pos(i);
                let active = self.chain.contains(&i);
                let u = self.reveal(i, t);
                if u == 0. {
                    continue;
                }
                c.save();
                if u < 1. {
                    let scale = 1. + 2.5 * (u - 1.).powi(3) + 1.5 * (u - 1.).powi(2);
                    c.translate((p.0, p.1 + 12. * (1. - u).powi(2)));
                    c.scale((scale, scale));
                    c.translate((-p.0, -p.1));
                }
                jewel(c, p.0, p.1, 66., 33., active, false);
                label(
                    &ch.to_string(),
                    p.0,
                    p.1 - 1.,
                    34.,
                    if active { WHITE } else { NIGHT },
                );
                c.restore();
                if let Some(ms) = self.reveal_age(i, t) {
                    shimmer(c, p, i, ms);
                }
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
                    label(icon, x, 684., 25., GOLD);
                    pill(c, x, 711., 54., 23., 11.5, 0xff485888);
                    pill(c, x, 711., 51., 20., 10., 0xff101432);
                    gem(c, x - 10., 711., 9.);
                    label(
                        &HINT_COST.to_string(),
                        x + 10.,
                        711.,
                        14.,
                        if self.gems() < HINT_COST {
                            0xffff8eaa
                        } else {
                            WHITE
                        },
                    )
                }
                label(name, x, 736., 14., WHITE)
            }
            if !self.mobile {
                label(
                    self.tr("Or type and press Enter"),
                    220.,
                    754.,
                    14.,
                    0xffc6cdef,
                );
            }
        }
        c.restore();
        l.board.apply(c);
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
        c.restore();
    }
}
// Tufts are deterministic so fur stays still between events.
fn fluffy(c: &Canvas, p: Pt, scale: f32, talk: f32, happy: bool) {
    c.save();
    c.translate(p);
    c.scale((scale, scale));
    let plum = 0xff392453;
    disk(c, (0., 3.), 32., 0x66452065);
    for side in [-1., 1.] {
        let ear = (side * 20., -20.);
        disk(c, ear, 12., 0xffb1a0f2);
        disk(c, (ear.0, -21.), 10., 0xfffff6ff);
        disk(c, (ear.0, -21.), 6., 0xffff96b3);
    }
    for i in 0..24 {
        let a = i as f32 * std::f32::consts::TAU / 24.;
        let r = 7. + (i * 7 % 5) as f32 * 0.5;
        disk(
            c,
            (24. * a.cos(), 21. * a.sin()),
            r,
            if a.sin() > 0.3 {
                0xffbebaf9
            } else {
                0xfffff8ff
            },
        );
    }
    c.draw_circle(
        (0., 0.),
        28.,
        &grad(-24., 54., &[0xfffffcff, 0xfff4f0ff, 0xffb1abed]),
    );
    for i in 0..156 {
        let angle = i as f32 * 2.4;
        let (u, v) = (angle.cos(), angle.sin());
        let r = 28. + ((i * 37) % 11) as f32 * 0.54;
        let col = if v > 0.4 { 0xffdbd8ff } else { 0xfffffaff };
        line(
            c,
            (24. * u, 22. * v),
            (r * u - 2. * v, (r - 3.) * v + 2. * u),
            1. + (i % 3) as f32 * 0.48,
            col,
        );
    }
    for side in [-1., 1.] {
        disk(c, (side * 10., 2.), 13., 0xfffffaf4);
        disk(c, (side * 18., 9.), 4.5, 0xffffa5b9);
        if happy {
            line(c, (side * 10. - 4., 3.), (side * 10., -1.), 3., plum);
            line(c, (side * 10., -1.), (side * 10. + 4., 3.), 3., plum);
        } else {
            disk(c, (side * 10., 1.), 5.9, plum);
            disk(c, (side * 10. - 1., -1.), 2.3, WHITE);
            disk(c, (side * 10. + 2., 3.), 1., 0xff9cdbff);
        }
        disk(c, (side * 13., 26.), 6., 0xffb6a4de);
        disk(c, (side * 13., 24.), 5.8, WHITE);
    }
    disk(c, (0., 6.), 2.2, plum);
    if talk > 0.1 || happy {
        disk(c, (0., 11.), 3.2 + 2. * talk, plum);
        disk(c, (0., 12. + talk), 1.8, 0xffff94a9)
    } else {
        line(c, (-3., 9.), (0., 11.), 1.7, plum);
        line(c, (0., 11.), (3., 9.), 1.7, plum);
    }
    star(c, 0., -16., 9., 0xffff992c);
    star(c, 0., -16., 5., GOLD);
    c.restore();
}
fn gem(c: &Canvas, x: f32, y: f32, r: f32) {
    c.save();
    c.translate((x, y));
    c.scale((r, r));
    let a = (-1., -0.21);
    let b = (-0.57, -0.79);
    let d = (0.57, -0.79);
    let e = (1., -0.21);
    let f = (0., 0.93);
    let l = (-0.48, -0.21);
    let h = (0.48, -0.21);
    let top = (0., -0.79);
    let tri = |u: Pt, v: Pt, w: Pt, color| {
        let mut path = drawnui::skia::PathBuilder::new();
        path.move_to(u).line_to(v).line_to(w).close();
        c.draw_path(&path.detach(), &paint(color));
    };
    tri(a, e, f, 0xff0f89da);
    tri(a, b, e, 0xff7afaff);
    tri(b, d, e, 0xff7afaff);
    tri(a, b, l, 0xff55d8ff);
    tri(b, top, l, 0xffe3ffff);
    tri(l, top, h, 0xffa4ffff);
    tri(top, d, h, 0xff73ecff);
    tri(d, e, h, 0xff3fa6ff);
    tri(a, l, f, 0xff21bdf5);
    tri(l, h, f, 0xff58f3ff);
    tri(h, e, f, 0xff2878df);
    star(c, -0.47, -0.42, 0.39, WHITE);
    c.restore();
}
const MINT: u32 = 0xff55ffde;
fn cheer(c: &Canvas, (x, y): Pt, size: f32, talk: f32, happy: bool, animate: bool, age: f32) {
    let u = (age / 850.).clamp(0., 1.);
    let bounce = if animate && happy {
        (u * std::f32::consts::TAU).sin().abs() * (1. - u)
    } else {
        0.
    };
    fluffy(
        c,
        (x, y - 14. * bounce),
        size * (1. + 0.12 * bounce),
        talk,
        happy,
    );
    if happy && animate && u < 1. {
        for (dx, dy) in [(-24., -26.), (20., -35.), (-5., -41.)] {
            let r = size * (1. - u) * 7.;
            let a = x + dx * size;
            let b = y + dy * size - 28. * u;
            let mut path = drawnui::skia::PathBuilder::new();
            path.move_to((a, b + r))
                .cubic_to(
                    (a - 2. * r, b - r * 0.5),
                    (a - r * 0.5, b - 1.4 * r),
                    (a, b - r * 0.45),
                )
                .cubic_to(
                    (a + r * 0.5, b - 1.4 * r),
                    (a + 2. * r, b - r * 0.5),
                    (a, b + r),
                )
                .close();
            c.draw_path(&path.detach(), &paint(0xffff538d));
            disk(c, (a - r * 0.52, b - r * 0.38), r * 0.16, WHITE);
        }
    }
}

fn trail(c: &Canvas, start: Pt, p: Pt, over_target: bool) {
    let d = (p.0 - start.0).hypot(p.1 - start.1);
    if d <= 35. {
        return;
    }
    let count = (d / 12.).clamp(1., 160.) as usize;
    for n in 1..=count {
        let f = n as f32 / count as f32;
        let q = (start.0 + (p.0 - start.0) * f, start.1 + (p.1 - start.1) * f);
        disk(c, q, 4., 0x6632dcdc);
        disk(c, q, 2., MINT);
    }
    if !over_target {
        star(c, p.0, p.1, 10., MINT);
    }
}
// Each letter has its own short burst, synchronized with the clockwise entrance.
fn shimmer(c: &Canvas, p: Pt, i: usize, ms: f32) {
    if !(0.0..610.).contains(&ms) {
        return;
    }
    let fade = |color: u32, intensity: f32| {
        (color & 0xffffff) | (((255. * intensity.clamp(0., 1.)) as u32) << 24)
    };
    let t = (ms / 610.).clamp(0., 1.);
    let pulse = (1. - t).powi(2);
    for (size, alpha) in [(4., 0.7), (9., 0.32), (16., 0.14)] {
        ring(c, p, 34. + t * 7., size, fade(MINT, pulse * alpha));
    }
    // Specular glint follows the upper rim, keeping the glyph legible.
    if (75.0..385.).contains(&ms) {
        let f = (ms - 75.) / 310.;
        let strength = (std::f32::consts::PI * f).sin();
        let angle = 3.14 + f * 3.14;
        let q = (p.0 + 32. * angle.cos(), p.1 + 32. * angle.sin());
        disk(c, q, 14. * strength, fade(WHITE, 0.25 * strength));
        star(c, q.0, q.1, 16. * strength, WHITE);
        c.save();
        c.clip_path(
            &drawnui::skia::Path::circle(p, 32., None),
            drawnui::skia::ClipOp::Intersect,
            true,
        );
        let x = p.0 - 53. + f * 106.;
        for (offset, width, a) in [(0., 16., 0.36), (13., 4., 0.58)] {
            line(
                c,
                (x + offset - 17., p.1 + 35.),
                (x + offset + 17., p.1 - 35.),
                width,
                fade(WHITE, strength * a),
            );
        }
        c.restore();
    }
    for n in 0..12 {
        let seed = (i * 17 + n * 31) % 23;
        let f = (ms - 35. - (seed % 6) as f32 * 19.) / (370. + (seed % 5) as f32 * 26.);
        if !(0.0..1.).contains(&f) {
            continue;
        }
        let angle = n as f32 * 2.4 + i as f32 * 0.87 + 0.16 * f;
        let r = 30. + (1. - (1. - f).powi(3)) * (12. + (seed % 8) as f32 * 2.);
        let x = p.0 + angle.cos() * r;
        let y = p.1 + angle.sin() * r + 7. * f * f;
        let intensity = (std::f32::consts::PI * f).sin();
        let col = [GOLD, WHITE, MINT][(i + n) % 3];
        if n % 3 == 0 {
            let size = (7. + (seed % 5) as f32) * intensity;
            disk(c, (x, y), size, fade(col, 0.17 * intensity));
            star(c, x, y, size, fade(col, intensity));
            star(c, x, y, size * 0.52, WHITE);
        } else {
            disk(c, (x, y), 2.1 * intensity, fade(col, intensity));
        }
    }
}

#[cfg(not(any(target_os = "emscripten", target_os = "android")))]
pub fn web_assets(dir: &std::path::Path) {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let game = Game::new(None);
    for (name, w, h) in [
        ("icon.png", 256, 256),
        ("og.jpg", 1200, 630),
        ("banner.jpg", 1280, 640),
        ("splash.jpg", 800, 1100),
    ] {
        let mut surface = surfaces::raster_n32_premul((w, h)).unwrap();
        let c = surface.canvas();
        c.clear(Color::from(NIGHT));
        if w == 256 {
            fluffy(c, (128., 124.), 3.5, 0., true);
        } else {
            c.save();
            c.scale((w as f32 / 440., h as f32 / 429.));
            effect(c, &game.sky, Rect::from_wh(440., 429.), 2., 0.);
            c.restore();
            if h > w {
                fluffy(c, (400., 345.), 6.4, 0., true);
                c.translate((-410., 442.));
            } else {
                c.translate(((w as f32 - 1200.) / 2., (h as f32 - 630.) / 2.));
                fluffy(c, (300., 310.), 5.8, 0., true);
            }
            let font = Font::from_typeface(game.face.clone(), 150.);
            let (_, b) = font.measure_str("TOTIPU", None);
            for (dy, col) in [(10., 0xff261953), (0., WHITE)] {
                c.draw_str(
                    "TOTIPU",
                    (810. - b.center_x(), 280. - b.center_y() + dy),
                    &font,
                    &paint(col),
                );
            }
            for (i, ch) in ["T", "O", "T", "I", "P", "U"].iter().enumerate() {
                let x = 615. + 78. * i as f32;
                jewel(c, x, 423., 66., 14., true, false);
                let f = Font::from_typeface(game.face.clone(), 40.);
                let (_, b) = f.measure_str(ch, None);
                c.draw_str(
                    ch,
                    (x - b.center_x(), 423. - b.center_y()),
                    &f,
                    &paint(WHITE),
                );
            }
        }
        // Pictures for web pages are JPEG; only the icon keeps PNG.
        let format = if name.ends_with(".png") {
            EncodedImageFormat::PNG
        } else {
            EncodedImageFormat::JPEG
        };
        let data = surface.image_snapshot().encode(None, format, 88).unwrap();
        fs::write(dir.join(name), data.as_bytes()).unwrap();
    }
}
