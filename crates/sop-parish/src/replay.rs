use crate::{App, Frame, ppm};
use sop_parish::centre;
use std::{
    error::Error,
    io::{self, BufRead},
    path::Path,
};
/// Line input for exercising the native game without an X display. A quit
/// completes exactly the same profile lifecycle as closing the window.
pub(crate) fn play(app: &mut App, input: impl BufRead) -> Result<(), Box<dyn Error>> {
    let mut frame = Frame::new();
    for line in input.lines() {
        let line = line?;
        let words: Vec<_> = line.split_whitespace().collect();
        use crate::shift::Action::*;
        match words.as_slice() {
            ["seat", "dennis"] => app.select_seat(Some(crate::residents::Resident::Dennis)),
            ["seat", "margaret"] => app.select_seat(Some(crate::residents::Resident::Margaret)),
            ["seat", "scout"] => app.select_seat(None),
            ["cross"] => app.walk_resident(),
            ["animate", ms] => {
                if let Some(s) = &mut app.shift {
                    s.household.animate(ms.parse()?);
                }
            }
            ["page"] if app.resident_seat().is_some() => {
                let s = app.shift.as_ref().unwrap();
                let r = app.resident_seat().unwrap();
                println!("{} {} {:?}", s.clock(), r.name(), s.resident_room(r));
            }
            ["company"] => app.act(Company),
            ["cups"] => app.act(Cups),
            ["wait"] => app.act(Wait),
            ["collect"] => app.act(Collect),
            ["kitchen"] => app.act(Kitchen),
            ["dennis"] => app.act(Dennis),
            ["margaret"] => app.act(Margaret),
            ["finish"] => app.act(Finish),
            ["again"] => app.act(Again),
            ["page"] if app.shift.is_some() => {
                let s = app.shift.as_ref().unwrap();
                println!(
                    "{} {:?} {:?} | {} | {}",
                    s.clock(),
                    app.location,
                    app.survey.scout,
                    s.errand(),
                    s.cue(app.location, app.survey.scout)
                );
                if app.location == crate::Location::Parish {
                    println!("{}", s.fire().sight());
                }
                if app.location == crate::Location::Muster {
                    println!("{}", s.muster_scene());
                }
                for entry in s.heard() {
                    println!("{entry}");
                }
            }
            ["gate"] => app.use_gate(),
            ["walk", q, r] => app.move_at(centre((q.parse()?, r.parse()?))),
            ["mark", x, y, u, v] => {
                app.draw_segment((x.parse()?, y.parse()?), (u.parse()?, v.parse()?))
            }
            ["bench"] => app.ward_click((160., 395.)),
            ["frame", path] => {
                frame.draw(app);
                ppm(&frame, Path::new(path))?;
            }
            ["quit"] => return Ok(()),
            _ => return Err(format!("Unknown replay command: {line}").into()),
        }
    }
    Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Replay ended without quit").into())
}
