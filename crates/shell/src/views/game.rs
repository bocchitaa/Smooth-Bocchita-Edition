//! The button of game mode: a pad, a stick of memory or an arcade box that fills with colour.
use crate::ui::Ui;
use smooth_compose::Painter;
use smooth_core::color::Color;
use smooth_core::config::GameIcon;
use smooth_core::{rect, Rect};

/// Drawn on a square of 100 by 100. `body` is the shape itself, `part` what stands out on it, `hole` what lies behind.
struct Pen<'a, 'p> {
    p: &'a Painter<'p>,
    at: Rect,
}
impl Pen<'_, '_> {
    fn bar(&self, x: f32, y: f32, right: f32, bottom: f32, round: f32, col: Color) {
        let k = self.at.w / 100.0;
        self.p.fill(rect(self.at.x + x * k, self.at.y + y * k, (right - x) * k, (bottom - y) * k), round * k, col);
    }
    fn dot(&self, x: f32, y: f32, radius: f32, col: Color) {
        self.bar(x - radius, y - radius, x + radius, y + radius, radius, col);
    }
    fn shape(&self, points: &[(f32, f32)], col: Color) {
        let k = self.at.w / 100.0;
        let points: Vec<_> = points.iter().map(|(x, y)| (self.at.x + x * k, self.at.y + y * k)).collect();
        self.p.shape(&points, col);
    }
    fn icon(&self, i: GameIcon, body: Color, part: Color, hole: Color) {
        match i {
            GameIcon::Pad => {
                self.bar(14.0, 24.0, 86.0, 62.0, 19.0, body);
                let grip = [(15.0, 38.0), (40.0, 58.0), (28.0, 72.0), (20.0, 79.0), (9.0, 78.0), (5.0, 68.0)];
                self.shape(&grip, body);
                self.shape(&grip.map(|(x, y)| (100.0 - x, y)), body);
                self.dot(15.0, 70.0, 10.0, body);
                self.dot(85.0, 70.0, 10.0, body);
                self.bar(23.0, 39.0, 43.0, 46.0, 2.0, part);
                self.bar(29.5, 32.5, 36.5, 52.5, 2.0, part);
                for (x, y) in [(67.0, 34.0), (67.0, 51.0), (58.5, 42.5), (75.5, 42.5)] {
                    self.dot(x, y, 4.0, part);
                }
            }
            GameIcon::Ram => {
                self.bar(4.0, 26.0, 96.0, 66.0, 5.0, body);
                for i in 0..4 {
                    let x = 14.0 + i as f32 * 19.0;
                    self.bar(x, 33.0, x + 14.0, 55.0, 2.0, part);
                }
                // The feet, with the gap that shows which way round it goes.
                for i in (0..10).filter(|i| *i != 4) {
                    let x = 10.0 + i as f32 * 8.2;
                    self.bar(x, 68.0, x + 5.5, 77.0, 0.0, body);
                }
            }
            GameIcon::Arcade => {
                self.bar(20.0, 3.0, 80.0, 19.0, 4.0, body);
                let half = [(25.0, 22.0), (25.0, 56.0), (16.0, 68.0), (16.0, 73.0), (23.0, 73.0), (23.0, 97.0)];
                let whole: Vec<_> = half.into_iter().chain(half.into_iter().rev().map(|(x, y)| (100.0 - x, y))).collect();
                self.shape(&whole, body);
                self.bar(32.0, 28.0, 68.0, 53.0, 3.0, part);
                for (x, y, r) in [(35.0, 62.0, 4.0), (56.5, 62.5, 3.5), (67.5, 62.5, 3.5)] {
                    self.dot(x, y, r, hole);
                }
                self.bar(41.0, 79.0, 59.0, 90.0, 2.0, hole);
            }
        }
    }
}

/// Grey, and filled with the colour of Smooth from the bottom up to `st.game_fill`.
pub fn draw(ui: &mut Ui, at: Rect) {
    let (c, icon, full) = (ui.c, ui.st.cfg.games.icon, ui.st.game_fill.clamp(0.0, 1.0));
    let ground = c.solid.alpha(1.0);
    let grey = ground.mix(c.text.alpha(1.0), 0.42);
    Pen { p: ui.p, at }.icon(icon, grey, ground, ground);
    if full > 0.0 {
        let h = at.h * full;
        ui.p.clip(rect(at.x, at.bottom() - h, at.w, h));
        let deep = c.accent.mix(if c.dark { Color::BLACK } else { Color::WHITE }, 0.68);
        Pen { p: ui.p, at }.icon(icon, c.accent, deep, deep);
        ui.p.unclip();
    }
}
