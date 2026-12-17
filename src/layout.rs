use super::*;

// Each region owns a uniform scale and origin. Hit testing uses its inverse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub origin: Pt,
    pub scale: f32,
}
impl Region {
    fn at(screen: Pt, local: Pt, scale: f32) -> Self {
        Self {
            origin: (screen.0 - local.0 * scale, screen.1 - local.1 * scale),
            scale,
        }
    }
    pub fn local(self, p: Pt) -> Pt {
        (
            (p.0 - self.origin.0) / self.scale,
            (p.1 - self.origin.1) / self.scale,
        )
    }
    pub fn apply(self, c: &drawnui::skia::Canvas) {
        c.save();
        c.translate(self.origin);
        c.scale((self.scale, self.scale));
    }
    pub fn screen(self, p: Pt) -> Pt {
        (
            self.origin.0 + p.0 * self.scale,
            self.origin.1 + p.1 * self.scale,
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub header: Region,
    pub board: Region,
    pub wheel: Region,
    pub menu: Region,
    pub wide: bool,
    pub edge: f32,
    pub horizon: f32,
}
impl Layout {
    pub fn new(w: f32, h: f32) -> Self {
        let wide = w >= h;
        let (hs, board, wheel, horizon) = if wide {
            let hs = (h / 485.).min(w / 700.);
            let top = hs * 78.;
            let room = h - top;
            let mid = h * 0.5 + top * 0.5;
            let half = (w / 2.).min(room * 1.05);
            let b = (half / 388.).min(room / 346.);
            let r = (half / 440.).min(room / 400.);
            (
                hs,
                Region::at((w / 2. - half / 2., mid), (220., 216.), b),
                Region::at((w / 2. + half / 2., mid), (220., 580.), r),
                h * 0.74,
            )
        } else {
            let hs = (w / 440.).min(h / 780. * 1.23);
            let top = hs * 68.;
            let split = h * 380. / 780.;
            let b = ((split - top) / 312.).min(w / 370.);
            let r = ((h - split) / 400.).min(w / 440.);
            (
                hs,
                Region::at((w / 2., (top + split) / 2.), (220., 224.), b),
                Region::at((w / 2., (split + h) / 2.), (220., 580.), r),
                h * 0.55,
            )
        };
        let header = Region::at((w / 2., 39. * hs), (220., 39.), hs);
        let menu = Region::at(
            (w / 2., h / 2.),
            (220., 390.),
            if wide {
                (w / 786.).min(h / 482.)
            } else {
                (w / 440.).min(h / 780.)
            },
        );
        Self {
            header,
            board,
            wheel,
            menu,
            wide,
            edge: (w / hs / 2. - 220.).min(500.),
            horizon,
        }
    }
    // Keep scenery full bleed. Shift interactive regions and their inverse hit tests together.
    #[cfg(any(target_os = "android", target_os = "ios", test))]
    pub fn inset(w: f32, h: f32, insets: drawnui::Thickness, scale: f32) -> Self {
        let x = insets.left * scale;
        let y = insets.top * scale;
        let mut layout = Self::new(
            (w - x - insets.right * scale).max(1.),
            (h - y - insets.bottom * scale).max(1.),
        );
        for region in [
            &mut layout.header,
            &mut layout.board,
            &mut layout.wheel,
            &mut layout.menu,
        ] {
            region.origin.0 += x;
            region.origin.1 += y;
        }
        layout.horizon = if layout.wide {
            layout.horizon + y
        } else {
            layout.wheel.screen((220., 429.)).1
        };
        layout
    }
    pub fn gear(self) -> Pt {
        (399. + self.edge, 39.)
    }
    pub fn option(self, i: usize) -> Pt {
        if !self.wide {
            return (220., row(i));
        }
        (
            if i < 5 { 40. } else { 400. },
            if i < 5 {
                285. + i as f32 * 53.
            } else {
                285. + (i - 5) as f32 * 53. + if i >= 7 { 26.5 } else { 0. }
            },
        )
    }
    pub fn back(self) -> Pt {
        if self.wide {
            (220., 579.)
        } else {
            (220., 692.)
        }
    }
}
