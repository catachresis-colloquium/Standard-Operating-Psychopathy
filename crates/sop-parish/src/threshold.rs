use crate::{App, Frame, ppm};
use sop_parish::{GATE, centre};
use std::{fs, io, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Location {
    Dayroom,
    Kitchen,
    Muster,
    InnerDoor,
    Parish,
}

/// Native-window hit boxes, also used by the renderer and the headless replay.
pub(crate) const DOOR: (i32, i32, i32, i32) = (418, 143, 204, 335);
pub(crate) const BENCH: (i32, i32, i32, i32) = (58, 352, 265, 101);
fn hits(p: (f32, f32), (x, y, w, h): (i32, i32, i32, i32)) -> bool {
    p.0 >= x as f32 && p.0 < (x + w) as f32 && p.1 >= y as f32 && p.1 < (y + h) as f32
}
impl App {
    pub(crate) fn use_gate(&mut self) {
        if self.shift_done() || self.resident_seat().is_some() {
            return;
        }
        let (mut next, mut message) = match self.location {
            Location::Muster => return,
            Location::Kitchen => (Location::Dayroom, "Back in the dayroom."),
            Location::Dayroom => (Location::InnerDoor, "At the brass latch. E opens the gate."),
            Location::InnerDoor => (
                Location::Parish,
                "Outside St Gabriel's. Click a neighbouring hex to walk.",
            ),
            Location::Parish if self.survey.scout == GATE => (
                Location::InnerDoor,
                "Back inside. Your field book is with you.",
            ),
            Location::Parish => (Location::Parish, "Walk back to St Gabriel's Gate at (0,0)."),
        };
        if self.location == Location::InnerDoor && next == Location::Parish {
            self.pan = centre(GATE);
        }
        if self.location != next {
            self.time_passes();
        }
        if self.location == Location::Parish && next == Location::InnerDoor {
            if let Some(s) = &mut self.shift {
                s.household.animate(crate::residents::DURATION);
            }
            self.arrived_home();
            if let Some(s) = &self.shift {
                if s.fire() != crate::shift::Fire::Quiet {
                    next = Location::Muster;
                    message = s.muster_scene();
                }
            }
        }
        if self.location == Location::InnerDoor && next == Location::Parish {
            if let Some(s) = &mut self.shift {
                s.leave_ward();
            }
        }
        self.location = next;
        self.status = message.into();
    }
    pub(crate) fn ward_click(&mut self, p: (f32, f32)) {
        if self.shift_done()
            || matches!(
                self.location,
                Location::Parish | Location::Kitchen | Location::Muster
            )
        {
            return;
        }
        if hits(p, DOOR) {
            self.use_gate();
        } else if hits(p, BENCH) {
            if self.location != Location::Dayroom {
                self.time_passes();
            }
            self.location = Location::Dayroom;
            self.status = "At the dayroom bench.".into();
        }
    }
}

/// Record the same commands and frame buffer used in the interactive window.
pub(crate) fn record(dir: &Path) -> io::Result<()> {
    fs::create_dir(dir)?;
    let mut app = App::default();
    let mut frame = Frame::new();
    let mut capture = |name: &str, app: &App| {
        frame.draw(app);
        ppm(&frame, &dir.join(name))
    };
    capture("01-dayroom.ppm", &app)?;
    app.ward_click((500., 295.));
    capture("02-inner-door.ppm", &app)?;
    app.use_gate();
    capture("03-parish-gate.ppm", &app)?;
    app.move_at(centre((1, 0)));
    let points = [(-58, 30), (-48, 16), (-41, 22), (-31, 9)];
    for pair in points.windows(2) {
        app.draw_segment(pair[0], pair[1]);
    }
    capture("04-sams.ppm", &app)?;
    app.move_at(centre(GATE));
    capture("05-back-at-gate.ppm", &app)?;
    app.use_gate();
    app.ward_click((160., 395.));
    capture("06-home.ppm", &app)?;
    app.use_gate();
    app.use_gate();
    capture("07-reopened-map.ppm", &app)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate_round_trip_keeps_exact_field_book() {
        let mut a = App::default();
        a.ward_click((0., 0.));
        assert_eq!(a.location, Location::Dayroom);
        a.ward_click((500., 295.));
        assert_eq!(a.location, Location::InnerDoor);
        a.use_gate();
        assert_eq!(a.location, Location::Parish);
        assert_eq!(a.survey.scout, GATE);
        let previous = a.survey.observed.clone();
        a.move_at(centre((1, 0)));
        a.draw_segment((4, 7), (8, 3));
        a.draw_segment((8, 3), (12, 9));
        let notes = a.ink.segments().to_vec();
        let known = a.survey.observed.clone();
        assert!(known.is_superset(&previous) && known.len() > previous.len());
        a.use_gate();
        assert_eq!(a.location, Location::Parish);
        assert_eq!(a.survey.scout, (1, 0));
        a.move_at(centre(GATE)); // first click walks home; second operates the gate
        assert_eq!(a.location, Location::Parish);
        a.move_at(centre(GATE));
        assert_eq!(a.location, Location::InnerDoor);
        a.ward_click((160., 395.));
        a.draw_segment((0, 0), (1, 1));
        a.move_at(centre((0, 1)));
        assert_eq!(a.location, Location::Dayroom);
        assert_eq!(a.survey.scout, GATE);
        assert_eq!(a.survey.observed, known);
        assert_eq!(a.ink.segments(), notes);
        a.use_gate();
        a.use_gate();
        assert_eq!(a.location, Location::Parish);
        assert_eq!(a.survey.observed, known);
        assert_eq!(a.ink.segments(), notes);
    }
}
