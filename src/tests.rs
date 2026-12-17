use super::*;
#[test]
fn all_puzzles() {
    let mut g = Game::new(None);
    for lang in 1..=6 {
        g.switch(lang);
        assert_eq!(g.levels().lines().count(), 50);
        for level in 0..50 {
            assert_eq!(g.level, level);
            let size = match level + 1 {
                1..=2 => 3,
                3..=10 => 4,
                11..=20 => 5,
                21..=30 | 41..=50 => 6,
                _ => 7,
            };
            assert_eq!(g.letters.len(), size);
            assert_eq!(g.words[0].answer.chars().count(), size);
            let mut cells = std::collections::HashMap::new();
            for i in 0..g.words.len() {
                let w = &g.words[i];
                for (&c, ch) in w.cells.iter().zip(w.answer.chars()) {
                    assert!(c.0 < 7 && c.1 < 7);
                    assert_eq!(*cells.entry(c).or_insert(ch), ch);
                }
                let answer = w.answer;
                if g.done() {
                    break;
                }
                for (j, ch) in answer.chars().enumerate() {
                    let (x, y) = g.pos(
                        (0..g.letters.len())
                            .find(|i| g.letters[*i] == ch && !g.chain.contains(i))
                            .unwrap(),
                    );
                    g.pointer(if j == 0 { P::Down } else { P::Move }, x, y, 1.);
                    if j + 1 == answer.chars().count() {
                        assert_eq!(g.guess(), answer);
                        g.pointer(P::Up, x, y, 2.);
                    }
                }
                assert_ne!(g.found & (1 << i), 0);
            }
            assert!(g.done());
            g.pointer(P::Down, 220., 620., 3.);
        }
        assert_eq!(g.level, 0);
    }
}
#[test]
fn preserve_started_board_until_next_level() {
    let path = std::env::temp_dir().join(format!("totipu-old-{}.test", std::process::id()));
    fs::write(&path, "0 1 8 -1").unwrap();
    let mut g = Game::new(Some(path.clone()));
    g.switch(1);
    assert_eq!(g.words[0].answer, "STAR");
    g.persist();
    g.switch(1);
    assert_eq!(
        (g.words[0].answer, g.found, g.hints, g.gems()),
        ("STAR", 1, 8, 2)
    );
    g.next();
    g.hint(1.);
    g.switch(1);
    assert_eq!(g.words[0].answer, "EAT");
    assert_ne!(g.hints, 0);
    fs::remove_file(path).unwrap();
}
#[test]
fn resume_after_level_40() {
    let path = std::env::temp_dir().join(format!("totipu-40-{}.test", std::process::id()));
    let mut g = Game::new(Some(path.clone()));
    g.switch(1);
    g.load(39);
    g.earnings[1] = 40;
    while !g.done() {
        g.hint(1.);
    }
    let balance = g.gems();
    let mut resumed = Game::new(Some(path.clone()));
    resumed.switch(1);
    assert_eq!(resumed.level, 39);
    assert!(resumed.done());
    resumed.next();
    resumed.hint(2.);
    let mut g = Game::new(Some(path.clone()));
    g.switch(1);
    assert_eq!(
        (g.level, g.letters.len(), g.gems()),
        (40, 6, balance - HINT_COST)
    );
    assert_ne!(g.hints, 0);
    fs::remove_file(path).unwrap();
}
#[test]
fn save_and_reopen() {
    let path = std::env::temp_dir().join(format!("totipu-{}.test", std::process::id()));
    let mut g = Game::new(Some(path.clone()));
    g.switch(1);
    g.hint(1.);
    for ch in "CAT".chars() {
        g.pick(
            g.pos(
                (0..g.letters.len())
                    .find(|i| g.letters[*i] == ch && !g.chain.contains(i))
                    .unwrap(),
            ),
        )
    }
    g.submit(2.);
    let mut r = Game::new(Some(path.clone()));
    r.switch(1);
    assert_eq!((r.found, r.hints), (1, g.hints));
    assert_ne!(r.hints, 0);
    fs::remove_file(path).unwrap();
}
#[test]
fn scenery_every_five_levels() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let mut g = Game::new(None);
    g.switch(1);
    let mut surface = surfaces::raster_n32_premul((440, 780)).unwrap();
    let mut backgrounds = std::collections::HashSet::new();
    for area in 0..10 {
        for offset in [0, 4] {
            g.load(area * 5 + offset);
            g.draw(surface.canvas(), 440., 780., 2000.);
            let (key, sky) = g.cached_sky.as_ref().unwrap();
            assert_eq!(*key, [1, 6, 2, 3, 4, 5, 0, 7, 8, 9][area]);
            if offset == 0 {
                assert!(
                    backgrounds.insert(
                        sky.encode(None, EncodedImageFormat::JPEG, 85)
                            .unwrap()
                            .as_bytes()
                            .to_vec()
                    )
                );
                if let Some(dir) = std::env::var_os("TOTIPU_PREVIEW") {
                    let jpg = surface
                        .image_snapshot()
                        .encode(None, EncodedImageFormat::JPEG, 95)
                        .unwrap();
                    fs::write(
                        PathBuf::from(dir).join(format!("area{area}.jpg")),
                        jpg.as_bytes(),
                    )
                    .unwrap();
                }
            }
        }
    }
}
#[test]
fn preview() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let Some(dir) = std::env::var_os("TOTIPU_PREVIEW") else {
        return;
    };
    let mut g = Game::new(None);
    for (lang, level) in [(1, 0), (5, 15), (6, 29), (3, 7), (4, 26), (2, 26)] {
        g.switch(lang);
        g.settings = lang == 3;
        g.load(level);
        if lang == 5 {
            g.chain = vec![0, 1, 2];
        }
        if level == 29 {
            g.found = 3;
            g.hint(1.);
        }
        let mut s = surfaces::raster_n32_premul((440, 780)).unwrap();
        g.draw(s.canvas(), 440., 780., 2000.);
        let data = s
            .image_snapshot()
            .encode(None, EncodedImageFormat::PNG, 100)
            .unwrap();
        fs::write(
            PathBuf::from(&dir).join(format!("Board{lang}.png")),
            data.as_bytes(),
        )
        .unwrap();
    }
}
#[test]
fn keyboard_and_translations() {
    let mut g = Game::new(None);
    let source = [include_str!("art.rs"), include_str!("main.rs")].join("\n");
    let keys = source
        .split(".tr(\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(keys.len(), 23);
    for lang in 1..=6 {
        g.switch(lang);
        if lang != 1 {
            assert_eq!(g.dict.len(), keys.len());
            for key in &keys {
                assert!(!g.dict[key].is_empty())
            }
        }
        for level in 0..50 {
            g.load(level);
            for i in 0..g.words.len() {
                let answer = g.words[i].answer;
                for ch in answer.to_lowercase().chars() {
                    assert!(g.key(
                        KeyKind::Char,
                        "",
                        &ch.to_string(),
                        Modifiers::default(),
                        false
                    ));
                }
                assert_eq!(g.guess(), answer);
                g.clear();
            }
        }
    }
}
#[test]
fn android_policy_screen() {
    let mut g = Game::new(None);
    g.mobile = true;
    for (w, h) in [(440, 780), (844, 390)] {
        let mut surface = drawnui::skia::surfaces::raster_n32_premul((w, h)).unwrap();
        for lang in 1..=6 {
            g.switch(lang);
            g.toggle_menu();
            g.draw(surface.canvas(), w as f32, h as f32, 100.);
            let (x, y) = g.layout.menu.screen(g.menu_item(9));
            g.pointer(P::Down, x, y, 200.);
            assert!(g.privacy);
            g.draw(surface.canvas(), w as f32, h as f32, 300.);
            let (x, y) = g.layout.menu.screen(g.layout.back());
            g.pointer(P::Down, x, y, 400.);
            assert!(!g.settings && !g.privacy);
        }
    }
}
#[test]
fn settings_and_progress() {
    let path = std::env::temp_dir().join(format!("totipu-menu-{}.save", std::process::id()));
    fs::write(&path, "1 1 8").unwrap();
    fs::write(path.with_extension("settings"), "en true false true").unwrap();
    let mut g = Game::new(Some(path.clone()));
    g.pointer(P::Down, 399., 39., 0.);
    assert!(g.settings);
    g.pointer(P::Down, 220., row(1), 1.);
    assert_eq!((g.level, g.found, g.hints), (1, 1, 8));
    g.pointer(P::Down, 220., row(5), 2.);
    assert_eq!(g.tr("Settings"), "Podešavanja");
    assert_eq!((g.level, g.found, g.hints), (0, 0, 0));
    for i in [7, 8] {
        g.pointer(P::Down, 352., row(i), 3.)
    }
    g.pointer(P::Down, 220., 692., 4.);
    assert!(!g.settings);
    g.hint(5.);
    let mut r = Game::new(Some(path.clone()));
    assert_eq!(r.choice, 5);
    assert!(!r.motion && !r.sounds);
    assert_eq!(r.hints, g.hints);
    assert_ne!(r.hints, 0);
    r.switch(1);
    assert_eq!((r.level, r.found, r.hints), (1, 1, 8));
    for f in [
        path.with_extension("sr.save"),
        path.with_extension("settings"),
        path,
    ] {
        fs::remove_file(f).unwrap()
    }
}
#[test]
fn fonts_cover_all_text() {
    let mut g = Game::new(None);
    for lang in 1..=6 {
        g.switch(lang);
        let mut text = g.levels().to_string();
        for (key, value) in &g.dict {
            text.push_str(key);
            text.push_str(value);
        }
        for (_, name) in LANGS {
            text.push_str(name)
        }
        text.push_str(" · ? / 0123456789");
        for ch in text.chars().filter(|c| !c.is_control()) {
            assert_ne!(g.face.unichar_to_glyph(ch as i32), 0, "{lang}: {ch}");
        }
    }
}
#[test]
fn motion_respects_preferences() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let mut g = Game::new(None);
    let mut s = surfaces::raster_n32_premul((440, 780)).unwrap();
    g.switch(1);
    g.burst = 1000.;
    let mut render = |motion, t, complete| {
        g.motion = motion;
        g.found = if complete {
            (1 << g.words.len()) - 1
        } else {
            1
        };
        g.draw(s.canvas(), 440., 780., t);
        let mut crop = |x, y, w, h| {
            s.image_snapshot_with_bounds(drawnui::skia::IRect::from_xywh(x, y, w, h))
                .unwrap()
                .encode(None, EncodedImageFormat::PNG, 100)
                .unwrap()
                .as_bytes()
                .to_vec()
        };
        (
            crop(0, 0, 440, 429),
            crop(0, 429, 50, 180),
            crop(86, 450, 268, 260),
        )
    };
    let a = render(true, 3000., false);
    let b = render(true, 6000., false);
    assert!(a.0 == b.0, "upper scene changed while idle");
    assert!(a.1 != b.1, "water stopped");
    assert!(a.2 != b.2, "wheel stopped");
    assert!(a.0 != render(true, 1300., false).0);
    assert!(a.0 == render(true, 1650., false).0);
    assert!(render(true, 1700., true).0 != render(true, 3000., true).0);
    assert!(render(false, 1300., false) == render(false, 6000., false));
}
#[test]
fn button_alignment() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let mut g = Game::new(None);
    g.motion = false;
    for scale in [1., 1.25, 1.5, 2.] {
        let mut surface =
            surfaces::raster_n32_premul(((440. * scale) as i32, (780. * scale) as i32)).unwrap();
        for lang in 1..=6 {
            g.switch(lang);
            for mode in 0..3 {
                g.settings = mode == 2;
                g.load(if mode == 1 { 29 } else { 0 });
                g.found = (1 << g.words.len()) - 1;
                g.earnings[g.lang] = LEVEL_GEMS;
                let y = if g.settings { 692. } else { 620. };
                let c = surface.canvas();
                g.draw(c, 440. * scale, 780. * scale, 2000.);
                let pixels = surface.peek_pixels().unwrap();
                let mut top = i32::MAX;
                let mut bottom = 0;
                for row in ((y - 19.) * scale) as i32..((y + 19.) * scale) as i32 {
                    for x in (115. * scale) as i32..(325. * scale) as i32 {
                        if pixels.get_color((x, row)).g() > 180 {
                            top = top.min(row);
                            bottom = bottom.max(row)
                        }
                    }
                }
                assert!(bottom > top);
                let delta = (top + bottom + 1) as f32 / 2. - (y + 1.) * scale;
                assert!(
                    delta.abs() <= 1.5,
                    "lang {lang} mode {mode} scale {scale} offset {delta}"
                );
                if lang == 6 && mode == 0 && scale == 1.25 {
                    if let Some(dir) = std::env::var_os("TOTIPU_PREVIEW") {
                        let image = surface
                            .image_snapshot_with_bounds(drawnui::skia::IRect::from_xywh(
                                112, 724, 327, 100,
                            ))
                            .unwrap();
                        let png = image.encode(None, EncodedImageFormat::PNG, 100).unwrap();
                        fs::write(PathBuf::from(dir).join("Button.png"), png.as_bytes()).unwrap()
                    }
                }
            }
        }
    }
}
#[test]
fn responsive_play() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let mut g = Game::new(None);
    for (w, h) in [
        (360, 800),
        (768, 1024),
        (640, 640),
        (844, 390),
        (1024, 600),
        (960, 400),
        (375, 667),
    ] {
        let mut s = surfaces::raster_n32_premul((w, h)).unwrap();
        g.switch(1);
        g.earnings = [0; 7];
        g.settings = false;
        for mode in 0..3 {
            g.settings = mode == 1;
            if mode == 2 {
                g.found = (1 << g.words.len()) - 1;
                g.earnings[g.lang] = LEVEL_GEMS;
            }
            g.draw(s.canvas(), w as f32, h as f32, 2000.);
            if let Some(dir) = std::env::var_os("TOTIPU_PREVIEW") {
                let data = s
                    .image_snapshot()
                    .encode(None, EncodedImageFormat::PNG, 100)
                    .unwrap();
                fs::write(
                    PathBuf::from(dir).join(format!("Board{w}-{mode}.png")),
                    data.as_bytes(),
                )
                .unwrap();
            }
        }
        let l = g.layout;
        let tap = |g: &mut Game, (x, y): Pt| {
            assert!(x > 0. && x < w as f32 && y > 0. && y < h as f32);
            g.pointer(P::Down, x, y, 2200.);
        };
        tap(&mut g, l.wheel.screen((220., 620.)));
        assert_eq!(g.level, 1);
        tap(&mut g, l.header.screen(l.gear()));
        assert!(g.settings);
        tap(&mut g, l.menu.screen(l.option(6)));
        assert_eq!(g.lang, 6);
        tap(&mut g, l.menu.screen(l.back()));
        assert!(!g.settings);
        g.earnings = [0; 7];
        tap(&mut g, l.wheel.screen((53., 401.)));
        assert_eq!(g.hints, 0);
        tap(&mut g, l.wheel.screen((393., 688.)));
        assert_ne!(g.hints, 0);
        for (i, ch) in "КОТ".chars().enumerate() {
            let (x, y) = l
                .wheel
                .screen(g.pos(g.letters.iter().position(|&a| a == ch).unwrap()));
            g.pointer([P::Down, P::Move, P::Up][i], x, y, 2300.);
        }
        assert!(g.found != 0);
    }
}
#[test]
fn legacy_progress_is_copied_once() {
    let d = std::env::temp_dir().join(format!("totipu-migration-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let old = d.join("Starspell-v1.sr.save");
    fs::write(&old, "4 1 0").unwrap();
    let new = save_path(d.clone()).with_extension("sr.save");
    assert_eq!(fs::read_to_string(&new).unwrap(), "4 1 0");
    fs::write(&new, "7 0 0").unwrap();
    save_path(d.clone());
    assert_eq!(fs::read_to_string(&new).unwrap(), "7 0 0");
    fs::remove_file(old).unwrap();
    fs::remove_file(new).unwrap();
    fs::remove_dir(d).unwrap()
}
#[test]
fn gem_rewards_and_purchases() {
    let path = std::env::temp_dir().join(format!("totipu-gems-{}.save", std::process::id()));
    fs::write(&path, "0 0 0").unwrap();
    let mut g = Game::new(Some(path.clone()));
    g.switch(1);
    assert_eq!(g.gems(), 3);
    for i in 0..3 {
        g.hint(1.);
        assert_eq!(g.gems(), 2 - i);
    }
    let hints = g.hints;
    g.hint(2.);
    assert_eq!(g.hints, hints);
    assert_eq!(g.gems(), 0);
    for word in ["CAT", "ACT", "AT"] {
        if g.done() {
            break;
        }
        for ch in word.chars() {
            g.chain
                .push(g.letters.iter().position(|&c| c == ch).unwrap());
        }
        g.submit(4.);
    }
    assert!(g.done());
    assert_eq!(g.gems(), 2);
    g.hint(5.);
    assert_eq!(g.gems(), 2);
    let mut r = Game::new(Some(path.clone()));
    r.switch(1);
    assert!(r.done());
    assert_eq!(r.gems(), 2);
    r.next();
    assert_eq!(r.gems(), 2);
    r.switch(3);
    r.hint(6.);
    assert_eq!(r.gems(), 1);
    r.switch(1);
    assert_eq!(r.gems(), 1);
    let mut q = Game::new(Some(path.clone()));
    q.switch(1);
    assert_eq!(q.gems(), 1);
    q.hints = u64::MAX;
    q.hint(7.);
    assert_eq!(q.gems(), 1);
    fs::remove_file(path.with_extension("fr.save")).unwrap();
    fs::remove_file(path).unwrap();
}
#[test]
fn russian_rose_recovered_once() {
    let base = std::env::temp_dir().join(format!("totipu-rose-{}.save", std::process::id()));
    let ru = base.with_extension("ru.save");
    // Level 3, РАЗ and ЗА solved, О and А revealed by hints, two gems left.
    fs::write(&ru, "2 6 10 -1").unwrap();
    for attempt in 0..2 {
        let mut g = Game::new(Some(base.clone()));
        g.switch(6);
        assert_eq!(g.words[0].answer, "РОЗА");
        assert!(g.done());
        assert_eq!(g.gems(), 4);
        if attempt == 0 {
            continue;
        }
        g.pointer(P::Down, 220., 620., 100.);
        assert_eq!(g.level, 3);
        assert_eq!(g.gems(), 4);
        assert!(fs::read_to_string(&ru).unwrap().starts_with("3 "));
    }
    fs::remove_file(ru).unwrap();
}
#[test]
fn crossing_or_hint_can_finish_rose() {
    for hint_last in [true, false] {
        let mut g = Game::new(None);
        g.switch(6);
        g.load(2);
        g.found = 2;
        g.hints = 2;
        if hint_last {
            g.found |= 4;
            g.hint(100.);
            assert_eq!(g.gems(), 4);
        } else {
            g.hints |= 8;
            g.chain = vec![3, 2];
            g.submit(100.);
            assert_eq!(g.gems(), 5);
        }
        assert!(g.done());
        assert_eq!(g.found, 7);
    }
}
#[test]
fn hints_finish_every_puzzle() {
    let mut g = Game::new(None);
    for lang in 1..=6 {
        g.switch(lang);
        for level in 0..50 {
            g.load(level);
            g.earnings = [0; 7];
            g.earnings[lang] = 50;
            let start = g.gems();
            for _ in 0..49 {
                if g.done() {
                    break;
                }
                g.hint(10.);
            }
            assert!(g.done(), "{lang} / {level}");
            assert_eq!(
                g.gems(),
                start - i64::from(g.hints.count_ones()) * HINT_COST + LEVEL_GEMS
            );
        }
    }
}
#[test]
fn drag_preview_and_placement() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    for (w, h) in [(440, 780), (844, 390)] {
        let mut g = Game::new(None);
        g.switch(1);
        g.load(2);
        let mut s = surfaces::raster_n32_premul((w, h)).unwrap();
        let mut render = |g: &mut Game, t: f64, name: &str| {
            g.draw(s.canvas(), w as f32, h as f32, t);
            if let Some(dir) = std::env::var_os("TOTIPU_PREVIEW") {
                let data = s
                    .image_snapshot()
                    .encode(None, EncodedImageFormat::PNG, 100)
                    .unwrap();
                fs::write(
                    PathBuf::from(dir).join(format!("Board{w}-{name}.png")),
                    data.as_bytes(),
                )
                .unwrap();
            }
        };
        render(&mut g, 100., "start");
        let l = g.layout;
        for (j, i) in [2, 1, 0, 3].into_iter().enumerate() {
            let (x, y) = l.wheel.screen(g.pos(i));
            g.pointer(
                if j == 0 { P::Down } else { P::Move },
                x,
                y,
                200. + j as f64 * 50.,
            );
        }
        assert_eq!(g.matching_word(), Some(0));
        assert_eq!(g.found, 0);
        render(&mut g, 410., "spelling");
        let (x, y) = l.board.screen((220., 234.));
        g.pointer(P::Move, x, y, 450.);
        assert_eq!(g.matching_word(), Some(0));
        assert_eq!(g.found, 0);
        render(&mut g, 465., "hover");
        if w == 440
            && let Some(dir) = std::env::var_os("TOTIPU_DEMO")
        {
            let mut s = surfaces::raster_n32_premul((440, 780)).unwrap();
            let mut draw_frame = |g: &mut Game, n: usize| {
                g.draw(s.canvas(), 440., 780., 500. + n as f64 * 50.);
                let data = s
                    .image_snapshot()
                    .encode(None, EncodedImageFormat::PNG, 100)
                    .unwrap();
                fs::write(
                    PathBuf::from(&dir).join(format!("demo{n:02}.png")),
                    data.as_bytes(),
                )
                .unwrap();
            };
            // Separate instance keeps preview generation independent from input assertions.
            let mut demo = Game::new(None);
            demo.switch(1);
            demo.load(2);
            let mut from = demo.pos(2);
            demo.start_reveal(500.);
            for i in 0..16 {
                draw_frame(&mut demo, i);
            }
            demo.pointer(P::Down, from.0, from.1, 1300.);
            for n in 0usize..56 {
                let (to, part) = match n {
                    0..=5 => (demo.pos(1), n as f32 / 5.),
                    6..=10 => (demo.pos(0), (n - 5) as f32 / 5.),
                    11..=15 => (demo.pos(3), (n - 10) as f32 / 5.),
                    16..=28 => ((220., 234.), (n.saturating_sub(20) as f32) / 8.),
                    _ => ((220., 234.), 1.),
                };
                let q = (
                    from.0 + (to.0 - from.0) * part,
                    from.1 + (to.1 - from.1) * part,
                );
                demo.pointer(
                    if n == 33 { P::Up } else { P::Move },
                    q.0,
                    q.1,
                    1300. + n as f64 * 50.,
                );
                if part == 1. {
                    from = to;
                }
                draw_frame(&mut demo, n + 16);
                if n == 55 {
                    demo.pointer(P::Down, 47., 688., 4100.);
                    for i in 72..96 {
                        draw_frame(&mut demo, i);
                    }
                }
            }
        }
        g.pointer(P::Up, x, y, 500.);
        assert_eq!(g.found, 1);
        assert_eq!(g.placed, 1);
        assert_eq!(g.matching_word(), None);
        render(&mut g, 690., "cheer");
        g.key(KeyKind::Char, "", "star", Modifiers::default(), false);
        assert_eq!(g.matching_word(), None);
        g.clear();
        g.key(KeyKind::Char, "", "rat", Modifiers::default(), false);
        assert!(g.matching_word().is_some());
        g.key(KeyKind::Down, "Backspace", "", Modifiers::default(), false);
        assert_eq!(g.matching_word(), None);
    }
}
#[test]
fn reveal_on_start_and_shuffle() {
    let mut g = Game::new(None);
    g.switch(1);
    g.load(2);
    assert!(g.reveal_pending);
    g.speech = 90.;
    g.start_reveal(100.);
    assert_eq!(g.call.mouth((100. - g.speech) as f32), 0.);
    assert!(g.reveal(0, 140.) > 0.);
    assert_eq!(g.reveal(1, 140.), 0.);
    assert_eq!(g.reveal(3, 600.), 1.);
    g.pointer(P::Down, 47., 688., 700.);
    assert_eq!(g.reveal(3, 760.), 0.);
    assert_eq!(g.call.mouth((760. - g.speech) as f32), 0.);
    let (x, y) = g.pos(3);
    g.pointer(P::Down, x, y, 770.);
    assert_eq!(g.chain, vec![3]);
    assert_eq!(g.reveal_start, None);
    g.clear();
    g.next();
    assert!(g.reveal_pending);
    g.motion = false;
    g.start_reveal(900.);
    assert_eq!(g.reveal(3, 900.), 1.);
    g.pointer(P::Down, 47., 688., 950.);
    assert_eq!(g.reveal(3, 950.), 1.);
}
#[test]
fn no_match_clues_before_hover() {
    use drawnui::skia::{EncodedImageFormat, IRect, surfaces};
    let mut g = Game::new(None);
    g.switch(1);
    g.load(2);
    g.motion = false;
    let mut s = surfaces::raster_n32_premul((440, 780)).unwrap();
    let mut snapshot = |g: &mut Game| {
        g.draw(s.canvas(), 440., 780., 2000.);
        s.image_snapshot_with_bounds(IRect::from_xywh(0, 0, 440, 370))
            .unwrap()
            .encode(None, EncodedImageFormat::PNG, 100)
            .unwrap()
            .as_bytes()
            .to_vec()
    };
    let initial = snapshot(&mut g);
    g.chain = vec![2, 1, 0, 3];
    assert!(initial == snapshot(&mut g));
    g.drag = Some(g.pos(3));
    assert!(initial == snapshot(&mut g));
    g.drag = Some((220., 234.));
    let hover = snapshot(&mut g);
    assert!(initial != hover);
    g.chain.swap(0, 1);
    assert!(snapshot(&mut g) != hover);
    g.clear();
    assert!(snapshot(&mut g) == initial);
}

#[test]
fn android_safe_regions() {
    for (width, height, top, left, bottom) in [
        (1080., 2408., 40., 0., 48.),
        (1080., 2408., 26., 0., 0.),
        (2408., 1080., 0., 26., 0.),
    ] {
        let l = Layout::inset(
            width,
            height,
            drawnui::Thickness {
                left,
                top,
                right: 0.,
                bottom,
            },
            3.,
        );
        let gear = l.header.screen(l.gear());
        assert!(gear.1 - 24. * l.header.scale >= top * 3.);
        for p in [(47., 688.), (393., 688.), (220., 477.), (220., 685.)] {
            let screen = l.wheel.screen(p);
            assert!(screen.0 > left * 3. && screen.0 < width);
            assert!(screen.1 > top * 3. && screen.1 < height - bottom * 3.);
            assert!(near(l.wheel.local(screen), p, 0.01));
        }
        if !l.wide {
            assert!(l.horizon > l.wheel.screen((220., 421.)).1);
        }
    }
}

#[test]
fn voice_reactions_without_motion() {
    let mut g = Game::new(None);
    g.switch(1);
    g.load(2);
    g.motion = false;
    g.pointer(P::Down, 53., 401., 100.);
    assert!(g.call.mouth(50.) > 0.);
    g.chain = vec![0, 1, 2, 3];
    g.submit(200.);
    assert_eq!(g.call, voice::Call::Miss);
    g.hint(300.);
    assert_eq!(g.call, voice::Call::Hint);
    for (i, word) in ["STAR", "ART", "RAT", "SAT"].iter().enumerate() {
        if g.done() {
            break;
        }
        g.chain = word
            .chars()
            .map(|ch| g.letters.iter().position(|&c| c == ch).unwrap())
            .collect();
        g.submit(500. + i as f64 * 600.);
        if !g.done() {
            assert_eq!(g.call, voice::Call::Correct);
        }
    }
    assert!(g.done());
    assert_eq!(g.call, voice::Call::Celebrate);
}

#[test]
fn victory_glow_continues_past_grid() {
    use drawnui::skia::surfaces;
    let mut game = Game::new(None);
    game.switch(1);
    game.load(25);
    game.found = (1 << game.words.len()) - 1;
    for (w, h) in [(960, 540), (768, 1024)] {
        let mut s = surfaces::raster_n32_premul((w, h)).unwrap();
        let mut sample = |burst: f64| {
            game.burst = burst;
            game.draw(s.canvas(), w as f32, h as f32, 2080.);
            let (x, y) = game.layout.board.screen((449., 234.));
            let pixels = s.peek_pixels().unwrap();
            pixels.get_color((x as i32, y as i32)).r()
        };
        let background = sample(-5000.);
        let ring = sample(1000.);
        assert!(
            ring > background.saturating_add(15),
            "missing glow beyond old edge at {w}x{h}"
        );
    }
}
#[test]
fn celebration_preview() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let Some(dir) = std::env::var_os("BURST_PREVIEW") else {
        return;
    };
    let mut g = Game::new(None);
    g.switch(1);
    g.load(25);
    g.found = (1 << g.words.len()) - 1;
    g.burst = 1000.;
    let mut surface = surfaces::raster_n32_premul((960, 540)).unwrap();
    for frame in 0..48 {
        g.draw(
            surface.canvas(),
            960.,
            540.,
            1000. + frame as f64 * 1000. / 30.,
        );
        let data = surface
            .image_snapshot()
            .encode(None, EncodedImageFormat::JPEG, 95)
            .unwrap();
        fs::write(
            PathBuf::from(&dir).join(format!("burst{frame:02}.jpg")),
            data.as_bytes(),
        )
        .unwrap();
    }
}
