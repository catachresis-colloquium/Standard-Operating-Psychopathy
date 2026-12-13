mod progress;
mod render;
mod replay;
mod residents;
mod shift;
mod threshold;
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use render::{EDGE, Frame, H, W};
use sop_parish::{Point, Sketch, Survey, Tile, centre, geography, kernel, pick};
use std::{
    io::{self, Write},
    path::Path,
};
use threshold::Location;
struct App {
    shift: Option<shift::Shift>,
    location: Location,
    map: Vec<Tile>,
    survey: Survey,
    ink: Sketch,
    pan: (f32, f32),
    zoom: i16,
    physical: bool,
    observed: bool,
    show_ink: bool,
    status: String,
}
impl Default for App {
    fn default() -> Self {
        Self {
            shift: None,
            location: Location::Dayroom,
            map: geography(),
            survey: Survey::default(),
            ink: Sketch::default(),
            pan: (0., 0.),
            zoom: 100,
            physical: true,
            observed: true,
            show_ink: true,
            status: "The parish gate is across the dayroom.".into(),
        }
    }
}
impl App {
    fn screen(&self, p: (f32, f32)) -> (i32, i32) {
        let z = self.zoom as f32 / 100.;
        (
            (388. + (p.0 - self.pan.0) * z).round() as i32,
            (380. + (p.1 - self.pan.1) * z).round() as i32,
        )
    }
    fn world(&self, p: (f32, f32)) -> (f32, f32) {
        let z = self.zoom as f32 / 100.;
        ((p.0 - 388.) / z + self.pan.0, (p.1 - 380.) / z + self.pan.1)
    }
    fn magnify(&mut self, delta: i16, anchor: (f32, f32)) {
        let before = self.world(anchor);
        self.zoom = kernel::zoom(self.zoom + delta);
        let after = self.world(anchor);
        self.pan_by(before.0 - after.0, before.1 - after.1)
    }
    fn pan_by(&mut self, x: f32, y: f32) {
        self.pan = (
            (self.pan.0 + x).clamp(-410., 410.),
            (self.pan.1 + y).clamp(-330., 330.),
        )
    }
    fn draw_segment(&mut self, a: Point, b: Point) {
        if self.resident_seat().is_some() || self.shift_done() || self.location != Location::Parish
        {
            return;
        }
        if self.ink.add(a, b) {
            self.show_ink = true;
            self.status = "Pencil mark added.".into()
        } else {
            self.status = "Pencil limit or parish boundary.".into()
        }
    }
    fn move_at(&mut self, p: (f32, f32)) {
        if self.resident_seat().is_some() || self.shift_done() || self.location != Location::Parish
        {
            return;
        }
        if let Some(h) = pick(p.0, p.1) {
            if h == sop_parish::GATE && self.survey.scout == h {
                self.use_gate();
                return;
            }
            self.status = if self.survey.walk(h) {
                self.time_passes();
                if h == shift::SAMS {
                    self.visited_shop();
                }
                "Position recorded."
            } else {
                "Walk one adjacent hex at a time."
            }
            .into()
        }
    }
}
fn ppm(frame: &Frame, path: &Path) -> io::Result<()> {
    let mut f = io::BufWriter::new(std::fs::File::create(path)?);
    writeln!(f, "P6\n{W} {H}\n255")?;
    for p in &frame.0 {
        f.write_all(&p.to_be_bytes()[1..])?
    }
    f.flush()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::default();
    let mut frame = Frame::new();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [flag, path] = args.as_slice() {
        if flag == "--round-trip" {
            threshold::record(Path::new(path))?;
            return Ok(());
        }
        if flag == "--render" {
            app.use_gate();
            app.use_gate();
            app.move_at(centre((1, 0)));
            for points in [
                ((-46, 31), (-34, 19)),
                ((-34, 19), (-28, 25)),
                ((-28, 25), (-19, 13)),
            ] {
                app.draw_segment(points.0, points.1)
            }
            frame.draw(&app);
            ppm(&frame, Path::new(path))?;
            return Ok(());
        }
    }
    if args == ["--first-shift"] {
        return progress::with_profile(true, play_window);
    }
    if args == ["--shift-replay"] {
        return progress::with_profile(true, |app| replay::play(app, io::stdin().lock()));
    }
    if args == ["--field-replay"] {
        progress::with_profile(false, |app| replay::play(app, io::stdin().lock()))?;
        return Ok(());
    }
    if !args.is_empty() {
        return Err(
            "usage: sop-parish [--render FRAME.ppm | --round-trip NEW_DIRECTORY | --field-replay | --first-shift | --shift-replay]"
                .into(),
        );
    }
    progress::with_profile(false, play_window)
}

fn play_window(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let mut frame = Frame::new();
    let mut window = Window::new(
        "St Gabriel's | Parish survey",
        W,
        H,
        WindowOptions::default(),
    )?;
    window.set_target_fps(30);
    let save = Path::new("parish-local-scout.ink");
    let mut prev = None;
    let mut last_ink = None;
    let mut left_down = false;
    let mut last_frame = std::time::Instant::now();
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = std::time::Instant::now();
        if let Some(s) = &mut app.shift {
            s.household
                .animate(now.duration_since(last_frame).as_millis().min(100) as u16);
        }
        last_frame = now;
        let mouse = window.get_mouse_pos(MouseMode::Discard);
        let cursor = mouse.filter(|p| p.0 < EDGE as f32 && p.1 >= 68. && p.1 < 698.);
        for key in window.get_keys_pressed(KeyRepeat::No) {
            if app.shift.is_some() {
                use residents::Resident;
                match key {
                    Key::F1 | Key::F2 | Key::F3 => {
                        app.select_seat(match key {
                            Key::F2 => Some(Resident::Dennis),
                            Key::F3 => Some(Resident::Margaret),
                            _ => None,
                        });
                        prev = None;
                        last_ink = None;
                        left_down = window.get_mouse_down(MouseButton::Left);
                        continue;
                    }
                    _ if app.resident_seat().is_some() => {
                        if key == Key::W {
                            app.walk_resident();
                        }
                        continue;
                    }
                    _ => {}
                }
                use shift::Action::*;
                let action = match key {
                    Key::Key1 => Some(Company),
                    Key::Key2 => Some(Cups),
                    Key::Space => Some(Wait),
                    Key::B => Some(Collect),
                    Key::R => Some(Kitchen),
                    Key::D => Some(Dennis),
                    Key::M => Some(Margaret),
                    Key::H => Some(Finish),
                    Key::N => Some(Again),
                    _ => None,
                };
                if let Some(action) = action {
                    app.act(action);
                    continue;
                }
            }
            if key == Key::E {
                app.use_gate();
                prev = None;
                last_ink = None;
                left_down = window.get_mouse_down(MouseButton::Left);
                continue;
            }
            if app.location != Location::Parish {
                continue;
            }
            match key {
                Key::P => app.physical = !app.physical,
                Key::O => app.observed = !app.observed,
                Key::K => app.show_ink = !app.show_ink,
                Key::X => {
                    app.ink.clear();
                    app.status = "Pencil cleared.".into()
                }
                Key::S => {
                    app.status = match app.ink.save(save) {
                        Ok(()) => "Sketch saved.".into(),
                        Err(e) => format!("Save failed: {e}"),
                    }
                }
                Key::L => {
                    app.status = match Sketch::load(save) {
                        Ok(ink) => {
                            app.ink = ink;
                            app.show_ink = true;
                            "Sketch restored.".into()
                        }
                        Err(e) => format!("Load failed: {e}"),
                    }
                }
                Key::C => app.pan = centre(app.survey.scout),
                Key::Equal => app.magnify(10, (388., 380.)),
                Key::Minus => app.magnify(-10, (388., 380.)),
                _ => {}
            }
        }
        if app.resident_seat().is_some() {
            prev = None;
            last_ink = None;
            left_down = window.get_mouse_down(MouseButton::Left);
            frame.draw(app);
            window.update_with_buffer(&frame.0, W, H)?;
            continue;
        }
        if app.location != Location::Parish {
            let left = window.get_mouse_down(MouseButton::Left);
            if left && !left_down {
                if let Some(point) = mouse {
                    app.ward_click(point);
                }
            }
            left_down = left;
            last_ink = None;
            prev = None;
            frame.draw(app);
            window.update_with_buffer(&frame.0, W, H)?;
            continue;
        }
        let z = app.zoom as f32 / 100.;
        for (k, dx, dy) in [
            (Key::Left, -5., 0.),
            (Key::Right, 5., 0.),
            (Key::Up, 0., -5.),
            (Key::Down, 0., 5.),
        ] {
            if window.is_key_down(k) {
                app.pan_by(dx / z, dy / z)
            }
        }
        let left = window.get_mouse_down(MouseButton::Left);
        if let Some(p) = cursor {
            if let Some((_, dy)) = window.get_scroll_wheel() {
                if dy != 0. {
                    app.magnify(if dy > 0. { 10 } else { -10 }, p)
                }
            }
            if window.get_mouse_down(MouseButton::Right) {
                if let Some((x, y)) = prev {
                    app.pan_by((x - p.0) / z, (y - p.1) / z)
                }
            }
            let w = app.world(p);
            if left && (window.is_key_down(Key::LeftShift) || window.is_key_down(Key::RightShift)) {
                let pt = (w.0.round() as i16, w.1.round() as i16);
                if pick(w.0, w.1).is_some() {
                    if last_ink != Some(pt) {
                        app.draw_segment(last_ink.unwrap_or(pt), pt)
                    }
                    last_ink = Some(pt)
                } else {
                    last_ink = None
                }
            } else {
                last_ink = None;
                if left && !left_down {
                    app.move_at(w)
                }
            }
        } else {
            last_ink = None
        }
        prev = cursor;
        left_down = left;
        frame.draw(app);
        window.update_with_buffer(&frame.0, W, H)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_and_layers_preserve_ink() {
        let mut a = App::default();
        a.use_gate();
        a.use_gate();
        a.draw_segment((0, 0), (5, 8));
        let p = (299., 250.);
        let before = a.world(p);
        a.magnify(100, p);
        let after = a.world(p);
        assert!((after.0 - before.0).abs() < 0.001 && (after.1 - before.1).abs() < 0.001);
        a.physical = false;
        a.show_ink = false;
        a.pan_by(100., 50.);
        assert_eq!(a.ink.segments(), &[((0, 0), (5, 8))]);
        assert_eq!(a.survey.scout, (0, 0));
    }
}
