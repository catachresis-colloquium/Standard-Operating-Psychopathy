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
        match words.as_slice() {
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
