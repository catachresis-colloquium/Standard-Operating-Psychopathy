use crate::App;
use font8x8::{BASIC_FONTS, UnicodeFonts};
use sop_parish::{adjacent, centre};
pub const W: usize = 1120;
pub const H: usize = 740;
pub const EDGE: i32 = 776;
const INK: u32 = 0x263e35;
const PAPER: u32 = 0xf3eddb;
const PENCIL: u32 = 0x92391f;
pub struct Frame(pub Vec<u32>);
impl Frame {
    pub fn new() -> Self {
        Self(vec![PAPER; W * H])
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let a = x.clamp(0, W as i32) as usize;
        let b = (x + w).clamp(0, W as i32) as usize;
        if a >= b {
            return;
        }
        for row in y.max(0)..(y + h).min(H as i32) {
            self.0[row as usize * W + a..row as usize * W + b].fill(color);
        }
    }
    fn line(&mut self, a: (i32, i32), b: (i32, i32), width: i32, color: u32) {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            self.rect(
                a.0 + i * dx / n - width / 2,
                a.1 + i * dy / n - width / 2,
                width,
                width,
                color,
            )
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &str, size: i32, color: u32) {
        for (i, ch) in s.chars().enumerate() {
            if let Some(g) = BASIC_FONTS.get(ch) {
                for (r, v) in g.iter().enumerate() {
                    for c in 0..8 {
                        if v & (1 << c) != 0 {
                            self.rect(
                                x + (i as i32 * 8 + c) * size,
                                y + r as i32 * size,
                                size,
                                size,
                                color,
                            )
                        }
                    }
                }
            }
        }
    }
    pub fn draw(&mut self, app: &App) {
        if let Some((s, r)) = app
            .shift
            .as_ref()
            .and_then(|s| s.household.seat.map(|r| (s, r)))
        {
            self.resident_view(s, r);
            return;
        }
        if app.location != crate::Location::Parish {
            if let Some(s) = &app.shift {
                self.shift_room(app, s)
            } else {
                self.ward(app)
            };
            return;
        }
        self.0.fill(PAPER);
        let z = app.zoom as f32 / 100.;
        let radius = 40. * z;
        for (i, t) in app.map.iter().enumerate() {
            let (x, y) = app.screen(centre(t.hex));
            let color = match t.terrain {
                "woods" => 0x839d79,
                "farm" => 0xd6be87,
                "meadow" => 0xc3ce9c,
                "hills" => 0xc4b89b,
                "canal" => 0x85b6ba,
                "ward" => 0xe5cf9f,
                "prison" => 0xa7a59f,
                "school" => 0xb3b9b0,
                _ => 0xc9b8a5,
            };
            for dy in -(radius as i32)..=radius as i32 {
                let half = (3f32.sqrt() * (radius / 2.).min(radius - (dy as f32).abs())) as i32;
                self.rect(x - half, y + dy, 2 * half + 1, 1, 0xd4cdb8);
                self.rect(
                    x - half + 1,
                    y + dy,
                    2 * half - 1,
                    1,
                    if app.physical { color } else { 0xe6e0d2 },
                );
            }
            if app.physical {
                for j in 0..4 {
                    let px = x + (((j * 13 + i as i32 * 3) % 31 - 15) as f32 * z) as i32;
                    let py = y + (((j * 7 + i as i32) % 27 - 13) as f32 * z) as i32;
                    match t.terrain {
                        "woods" => {
                            self.line((px - 3, py + 3), (px, py - 3), 1, 0x587457);
                            self.line((px, py - 3), (px + 3, py + 3), 1, 0x587457);
                        }
                        "farm" => self.line((px - 4, py + 3), (px + 4, py - 3), 1, 0x9a885e),
                        "hills" => self.line((px - 3, py + 1), (px + 4, py - 1), 1, 0x9f9479),
                        _ => {}
                    }
                }
            }
        }
        if app.physical {
            for (i, a) in app.map.iter().enumerate() {
                for b in &app.map[i + 1..] {
                    if !adjacent(a.hex, b.hex) {
                        continue;
                    }
                    let p = app.screen(centre(a.hex));
                    let q = app.screen(centre(b.hex));
                    if a.road && b.road {
                        self.line(p, q, (4. * z).max(2.) as i32, 0x867761);
                        self.line(p, q, (2. * z).max(1.) as i32, 0xf4dfa9)
                    }
                    if a.terrain == "canal" && b.terrain == "canal" {
                        self.line(p, q, (5. * z).max(2.) as i32, 0x55909d)
                    }
                }
            }
        }
        let mut num = 0;
        for t in &app.map {
            let (x, y) = app.screen(centre(t.hex));
            if app.observed && app.survey.observed.contains(&t.hex) {
                self.rect(x - 2, y + (22. * z) as i32, 5, 3, 0x226e73);
            }
            if t.name != "-" {
                num += 1;
                if app.physical {
                    self.rect(x - 9, y - 9, 18, 18, INK);
                    self.text(x - 4, y - 4, &num.to_string(), 1, PAPER)
                }
            }
        }
        if app.show_ink {
            for &(a, b) in app.ink.segments() {
                self.line(
                    app.screen((a.0.into(), a.1.into())),
                    app.screen((b.0.into(), b.1.into())),
                    2,
                    PENCIL,
                )
            }
        }
        let (x, y) = app.screen(centre(app.survey.scout));
        self.rect(x + 8, y - 14, 9, 9, 0xf8f3e3);
        self.rect(x + 10, y - 12, 5, 5, 0xaa442b);
        self.rect(0, 0, W as i32, 68, INK);
        self.text(24, 14, "ST GABRIEL'S", 3, PAPER);
        self.text(26, 46, "PARISH SURVEY  /  FIELD SHEET 1974", 1, 0xcbdbbd);
        self.rect(EDGE, 68, W as i32 - EDGE, H as i32 - 68, 0xe5dfcd);
        self.rect(EDGE, 68, 2, H as i32 - 68, INK);
        let sidebar = EDGE + 20;
        self.text(sidebar, 91, "Gazetteer", 2, INK);
        for (i, t) in app.map.iter().filter(|t| t.name != "-").enumerate() {
            self.text(
                sidebar,
                129 + i as i32 * 23,
                &format!("{}  {}", i + 1, t.name),
                1,
                INK,
            )
        }
        self.text(sidebar, 363, "Field controls", 2, INK);
        for (i, s) in [
            "Click neighbour     Walk",
            "E at hex (0,0)      Enter ward",
            "Right drag / arrows Pan",
            "Wheel or +/-        Zoom",
            "C                   Centre scout",
            "P  Printed terrain and places",
            "O  Observations (teal ticks)",
            "K  Pencil overlay",
            "Shift + drag        Scrawl",
            "X  Clear pencil     S/L Save/load",
        ]
        .iter()
        .enumerate()
        {
            self.text(sidebar, 401 + i as i32 * 21, s, 1, INK)
        }
        let h = app.survey.scout;
        let t = app.map.iter().find(|t| t.hex == h).unwrap();
        self.text(sidebar, 620, "Scout position", 2, INK);
        self.text(
            sidebar,
            655,
            &format!(
                "({:+},{:+})  {}",
                h.0,
                h.1,
                if t.name == "-" { t.terrain } else { t.name }
            ),
            1,
            INK,
        );
        if app.physical {
            self.rect(0, 667, EDGE, 31, PAPER);
            for (i, (color, label)) in [
                (0x839d79, "Wood"),
                (0xc3ce9c, "Pasture"),
                (0xd6be87, "Farm"),
                (0xc4b89b, "Ridge"),
                (0x85b6ba, "Canal"),
                (0xc9b8a5, "Town"),
            ]
            .iter()
            .enumerate()
            {
                let x = 26 + 115 * i as i32;
                self.rect(x, 675, 12, 12, *color);
                self.text(x + 18, 677, label, 1, INK);
            }
        }
        self.text(
            736,
            28,
            &format!(
                "FIELD BOOK   {} OBSERVED  /  {} INK SEGMENTS",
                app.survey.observed.len(),
                app.ink.segments().len()
            ),
            1,
            PAPER,
        );
        self.rect(0, 698, W as i32, 42, INK);
        self.text(
            20,
            716,
            &format!(
                "{}%   MAP {}   SEEN {}   INK {}     {}",
                app.zoom,
                on(app.physical),
                on(app.observed),
                on(app.show_ink),
                app.status
            ),
            1,
            PAPER,
        );
        if let Some(s) = &app.shift {
            self.shift_outside(app, s);
        }
    }
}
mod first_shift;
mod residents;
mod ward;
fn on(b: bool) -> &'static str {
    if b { "ON" } else { "OFF" }
}
