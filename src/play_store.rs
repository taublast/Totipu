#[test]
fn play_store_art() {
    use drawnui::skia::{EncodedImageFormat, surfaces};
    let Some(dir) = std::env::var_os("PLAY_OUT") else {
        return;
    };
    let root = PathBuf::from(dir);
    let mut g = Game::new(None);
    g.mobile = true;
    let save = |s: &mut drawnui::skia::Surface, name: &str| {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let format = if name.ends_with(".jpg") {
            EncodedImageFormat::JPEG
        } else {
            EncodedImageFormat::PNG
        };
        let bytes = s.image_snapshot().encode(None, format, 95).unwrap();
        fs::write(path, bytes.as_bytes()).unwrap();
    };
    for (w, h) in [(512, 512), (1024, 500)] {
        let mut s = surfaces::raster_n32_premul((w, h)).unwrap();
        let c = s.canvas();
        c.save();
        c.scale((w as f32 / 440., h as f32 / 429.));
        effect(c, &g.sky, Rect::from_wh(440., 429.), 2., 0.);
        c.restore();
        if w == 512 {
            for (x, y, r) in [
                (52., 177., 22.),
                (456., 153., 26.),
                (393., 59., 12.),
                (91., 339., 15.),
            ] {
                star(c, x, y, r, WHITE);
            }
            fluffy(c, (256., 255.), 6.28, 0., false);
            save(&mut s, "art/icon.png");
        } else {
            for (x, y, r) in [
                (115., 170., 15.),
                (438., 132., 17.),
                (472., 341., 9.),
                (799., 118., 10.),
                (932., 298., 18.),
                (686., 365., 14.),
                (154., 367., 10.),
                (544., 98., 7.),
            ] {
                star(c, x, y, r, WHITE);
            }
            c.save();
            c.translate((274., 241.));
            c.rotate(-8., None);
            fluffy(c, (0., 0.), 4.4, 0.25, true);
            c.restore();
            let font = Font::from_typeface(g.face.clone(), 52.);
            for (i, ch) in ["T", "O", "T", "I", "P", "U"].iter().enumerate() {
                let a = i as f32 - 2.5;
                c.save();
                c.translate((676. + a * 78., 235. + a * a * 3.));
                c.rotate(a * 4., None);
                jewel(c, 0., 0., 73., 17., true, false);
                let (_, b) = font.measure_str(ch, None);
                c.draw_str(ch, (-b.center_x(), -b.center_y()), &font, &paint(WHITE));
                c.restore();
            }
            for (x, y, r) in [(555., 322., 11.), (769., 175., 8.), (872., 327., 12.)] {
                star(c, x, y, r, GOLD);
            }
            save(&mut s, "art/feature.jpg");
        }
    }
    if std::env::var_os("ART_ONLY").is_some() {
        return;
    }
    for (lang, code) in ["en-US", "es-ES", "fr-FR", "pt-BR", "sr", "ru-RU"]
        .iter()
        .enumerate()
    {
        g.switch(lang + 1);
        for (device, w, h, levels) in [
            ("phone", 1080, 1920, &[16, 3, 32, 24, 42, 26][..]),
            ("tablet-7", 1920, 1080, &[11, 8, 36, 28][..]),
            ("tablet-10", 2560, 1440, &[21, 4, 46, 34][..]),
        ] {
            for (i, &level) in levels.iter().enumerate() {
                g.load(level - 1);
                g.earnings[g.lang] = (level - 1) as i64;
                g.sounds = false;
                let mut s = surfaces::raster_n32_premul((w, h)).unwrap();
                let l = Layout::new(w as f32, h as f32);
                g.layout = l;
                let select = |g: &mut Game, idx: usize| {
                    let answer = g.words[idx].answer;
                    for ch in answer.chars() {
                        let j = g
                            .letters
                            .iter()
                            .enumerate()
                            .position(|(n, c)| *c == ch && !g.chain.contains(&n))
                            .unwrap();
                        g.pick(g.pos(j));
                    }
                };
                let victory = level == 26;
                if victory {
                    for k in 0..g.words.len() {
                        if g.found & (1 << k) == 0 {
                            select(&mut g, k);
                            g.submit(2675.);
                        }
                    }
                    assert!(g.done());
                } else if i == 3 {
                    select(&mut g, 1);
                    g.submit(200.);
                    g.hint(2590.);
                } else if i == 1 {
                    select(&mut g, 0);
                    g.submit(2520.);
                } else {
                    select(&mut g, 1);
                    g.submit(70.);
                    let wheel = g.letters.clone();
                    for seed in 1..=70 {
                        select(&mut g, 0);
                        let n = g.chain.len();
                        let mut crosses = 0;
                        for j in 1..n {
                            let lo = g.chain[j - 1].min(g.chain[j]);
                            let hi = g.chain[j - 1].max(g.chain[j]);
                            let between = |k: usize| lo < k && k < hi;
                            for k in j + 2..n {
                                if between(g.chain[k - 1]) != between(g.chain[k]) {
                                    crosses += 1;
                                }
                            }
                        }
                        if crosses <= 1 || seed == 70 {
                            break;
                        }
                        g.clear();
                        g.letters = wheel.clone();
                        let mut rng = (seed as u64) * 1079;
                        for j in (1..n).rev() {
                            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                            g.letters.swap(j, (rng >> 32) as usize % (j + 1));
                        }
                    }
                    let last = g.pos(*g.chain.last().unwrap());
                    g.drag = Some(last);
                    if i == 0 || i == 4 {
                        let max = g
                            .words
                            .iter()
                            .flat_map(|w| w.cells.iter())
                            .fold((0, 0), |(x, y), &(a, b)| (x.max(a), y.max(b)));
                        let a = (270f32 / (max.1 + 1) as f32)
                            .min(335. / (max.0 + 1) as f32)
                            .min(57.);
                        let cells = &g.words[0].cells;
                        let (x, y) = cells[cells.len() / 2];
                        let q = (
                            220. + (x as f32 - max.0 as f32 / 2.) * a,
                            234. + (y as f32 - max.1 as f32 / 2.) * a,
                        );
                        g.drag = Some(l.wheel.local(l.board.screen(q)));
                    }
                }
                g.draw(s.canvas(), w as f32, h as f32, 3000.);
                save(
                    &mut s,
                    &format!("listings/{code}/{device}/{:02}.jpg", i + 1),
                );
            }
            if std::env::var_os("SAMPLE").is_some() {
                break;
            }
        }
        if std::env::var_os("SAMPLE").is_some() {
            break;
        }
    }
}
