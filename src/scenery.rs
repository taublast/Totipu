use super::*;

fn polygon(c: &Canvas, points: &[Pt], color: u32) {
    let mut path = drawnui::skia::PathBuilder::new();
    path.move_to(points[0]);
    for &p in &points[1..] {
        path.line_to(p);
    }
    path.close();
    c.draw_path(&path.detach(), &paint(color));
}

// Frame the puzzle with still silhouettes at the edges of the 440 x 429 sky.
pub(super) fn hills(c: &Canvas, area: usize) {
    if area == 0 || area == 7 {
        return;
    }
    for side in 0..2 {
        c.save();
        if side == 1 {
            c.translate((440., 0.));
            c.scale((-1., 1.));
        }
        let y = side as f32 * 38.;
        let ink = 0xff141638;
        match area {
            1 | 4 => {
                for (x, h) in [(68., 84.), (42., 128.), (9., 198.)] {
                    let h = h - y * 0.6;
                    for j in 0..5 {
                        let top = 387. - h + j as f32 * h * 0.146;
                        let r = h * (0.09 + j as f32 * 0.025);
                        polygon(
                            c,
                            &[
                                (x, top),
                                (x + r, top + h * 0.32),
                                (x, top + h * 0.28),
                                (x - r, top + h * 0.32),
                            ],
                            if area == 1 { 0xff073137 } else { 0xff213368 },
                        );
                        if area == 4 {
                            polygon(
                                c,
                                &[
                                    (x, top),
                                    (x + r * 0.74, top + h * 0.235),
                                    (x, top + h * 0.19),
                                    (x - r * 0.74, top + h * 0.235),
                                ],
                                0xffbcdfff,
                            );
                        }
                    }
                }
            }
            2 => {
                for (x, b, h) in [(24., 395., 128. - y), (69., 415., 62.)] {
                    line(c, (x, b), (x, b - h), h * 0.12, ink);
                    for sign in [-1., 1.] {
                        let a = b - h * (0.55 + sign * 0.09);
                        let k = x + sign * h * 0.166;
                        line(c, (x, a), (k, a - 6.), h * 0.08, ink);
                        line(c, (k, a - 6.), (k, a - h * 0.19), h * 0.08, ink);
                    }
                }
            }
            3 => {
                let top = 204. + y;
                let mut trunk = drawnui::skia::PathBuilder::new();
                trunk
                    .move_to((-10., 401.))
                    .quad_to((4., top + 48.), (49., top))
                    .quad_to((18., top + 57.), (9., 401.))
                    .close();
                c.draw_path(&trunk.detach(), &paint(ink));
                for (dx, dy) in [
                    (-71., -15.),
                    (-59., 32.),
                    (-26., 47.),
                    (24., 51.),
                    (65., 24.),
                    (57., -26.),
                    (19., -39.),
                ] {
                    let mut leaf = drawnui::skia::PathBuilder::new();
                    leaf.move_to((49., top))
                        .quad_to(
                            (49. + dx * 0.62, top + dy * 0.5 - 42.),
                            (49. + dx, top + dy),
                        )
                        .quad_to((49. + dx * 0.55, top + dy * 0.55 - 14.), (49., top));
                    c.draw_path(&leaf.detach(), &paint(ink));
                }
            }
            5 => {
                for (x, top, r) in [
                    (59., 310. - y, 11.),
                    (28., 222. + y, 16.),
                    (7., 277. + y, 12.),
                ] {
                    c.draw_rect(
                        Rect::from_xywh(x - r, top, r * 2., 380. - top),
                        &grad(top, 145., &[0xff573280, ink]),
                    );
                    polygon(
                        c,
                        &[(x - r - 5., top), (x, top - 3. * r), (x + r + 5., top)],
                        ink,
                    );
                    line(c, (x, top - 3. * r), (x, top - 3. * r - 15.), 1.5, ink);
                    polygon(
                        c,
                        &[
                            (x, top - 3. * r - 15.),
                            (x + 17., top - 3. * r - 11.),
                            (x, top - 3. * r - 6.),
                        ],
                        0xfffc6188,
                    );
                    for dx in [-5., 5.] {
                        pill(c, x + dx, top + 16., 4., 12., 2., GOLD);
                    }
                }
            }
            6 => {
                line(c, (-7., 411.), (19., 271.), 19., ink);
                for (x, b, r) in [
                    (7., 168., 43.),
                    (64., 241., 29.),
                    (31., 203., 32.),
                    (4., 289., 32.),
                ] {
                    let b = b + y;
                    line(c, (11., 317.), (x, b), 7., ink);
                    disk(c, (x, b), r, 0xff9e3869);
                    for j in 0..26 {
                        let a = j as f32 * 2.4;
                        let d = r * (j as f32 / 26.).sqrt();
                        let pos = (x + a.cos() * d, b + a.sin() * d - 8.);
                        disk(
                            c,
                            pos,
                            r * 0.38,
                            if a.sin() < -0.32 {
                                0xffffaac1
                            } else {
                                0xffeb719e
                            },
                        );
                        disk(c, (pos.0 + 2., pos.1 - 4.), 2., 0xffffdada);
                    }
                }
            }
            8 => {
                for (x, h, dx) in [
                    (52., 100., 27.),
                    (17., 202. - y, 9.),
                    (35., 137., 18.),
                    (4., 92., -6.),
                ] {
                    let top = 378. - h;
                    let a = (x + dx, top);
                    let b = (x + dx - 17., top + 42.);
                    let d = (x + dx + 18., top + 39.);
                    let m = (x + dx + 2., top + 53.);
                    polygon(c, &[a, d, (x + 16., 391.), (x - 16., 391.), b], 0xff3344ad);
                    polygon(c, &[a, b, m], 0xff9dfafa);
                    polygon(c, &[a, d, m], 0xffad8cff);
                    polygon(c, &[b, m, (x, 388.), (x - 15., 388.)], 0xff368cd9);
                    line(c, a, b, 2., WHITE);
                }
            }
            9 => {
                for (x, b, r) in [
                    (35., 188. + y, 49.),
                    (73., 315. - y * 0.44, 25.),
                    (10., 325. + y, 19.),
                ] {
                    polygon(
                        c,
                        &[
                            (x - r, b),
                            (x + r, b),
                            (x + r * 0.64, b + r * 0.53),
                            (x, b + r * 1.2),
                            (x - r * 0.72, b + r * 0.42),
                        ],
                        ink,
                    );
                    polygon(
                        c,
                        &[(x - r, b), (x, b + r * 1.2), (x - r * 0.72, b + r * 0.42)],
                        0xff7046ab,
                    );
                    pill(c, x, b, 2. * r, 9., 4., 0xff82e6dd);
                    line(c, (x, b), (x, b - r * 0.6), 4., ink);
                    disk(c, (x, b - r * 0.68), r * 0.42, 0xffde7fcf);
                    disk(c, (x + r * 0.22, b - r * 0.87), r * 0.23, 0xffffc6ed);
                }
            }
            _ => {}
        }
        c.restore();
    }
}

pub(super) fn meadow(c: &Canvas, area: usize, time: f32) {
    for side in 0..2 {
        c.save();
        if side == 1 {
            c.translate((440., 0.));
            c.scale((-1., 1.));
        }
        let t = time + side as f32 * 4. + area as f32;
        for i in 0..9 {
            let a = i as f32 * 2.39;
            let x = 38. + a.cos() * 30.;
            let y = 517. + a.sin() * 60.;
            line(c, (x, y), (x - 6., y + 21.), 2., 0xff51915e);
            for j in 0..5 {
                let v = j as f32 * 1.257;
                disk(
                    c,
                    (x + 3. * v.cos(), y + 3. * v.sin()),
                    2.6,
                    if i % 2 == 0 { WHITE } else { 0xfffc84af },
                );
            }
            disk(c, (x, y), 2.4, GOLD);
        }
        c.save();
        c.translate((39. + t.sin() * 22., 477. + (t * 1.45).sin() * 15.));
        c.rotate(21. * t.cos(), None);
        let flap = 0.67 + 0.32 * (t * 10.).sin();
        for sign in [-1., 1.] {
            let x = sign * flap;
            let color = if side == 0 { 0xffffb43c } else { 0xff68f4fe };
            disk(c, (x * 6., 4.), 4.8 * flap, color);
            disk(c, (x * 9., -4.), 7.8 * flap, NIGHT);
            disk(c, (x * 9., -4.), 6.3 * flap, color);
            disk(c, (x * 11., -6.), 2. * flap, WHITE);
        }
        line(c, (0., -6.), (0., 6.), 3., NIGHT);
        c.restore();
        let p = (38. + (t * 0.55).sin() * 14., 604. + (t * 0.79).sin() * 6.);
        disk(c, (p.0, p.1 - 6.), 4., NIGHT);
        disk(c, p, 7., 0xffff475b);
        line(c, (p.0, p.1 - 6.), (p.0, p.1 + 6.), 1., NIGHT);
        for s in [-3., 3.] {
            disk(c, (p.0 + s, p.1), 1.7, NIGHT);
        }
        c.restore();
    }
}
