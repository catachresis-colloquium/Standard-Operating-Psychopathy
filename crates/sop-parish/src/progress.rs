use crate::{App, Location};
use sop_parish::{GATE, Sketch, Survey, centre, kernel, private_replace};
use std::{
    collections::BTreeSet,
    env,
    error::Error,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const HEADER: &str = "SOP-SCOUT/1 1974 local-scout";
const MAX_BYTES: u64 = 65536;
fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid scout save. The existing file was preserved.",
    )
}
fn directory() -> io::Result<PathBuf> {
    let root = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".local/state"))
        })
        .ok_or_else(|| {
            io::Error::other("Set HOME or XDG_STATE_HOME to store the scout's progress.")
        })?;
    Ok(root.join("st-gabriels-parish"))
}
fn write(app: &App, out: &mut File) -> io::Result<()> {
    let area = match app.location {
        Location::Parish => "parish",
        Location::Dayroom => "dayroom",
        Location::InnerDoor => "door",
    };
    writeln!(
        out,
        "{HEADER}\n{area} {} {}\n{}",
        app.survey.scout.0,
        app.survey.scout.1,
        app.survey.observed.len()
    )?;
    for (q, r) in &app.survey.observed {
        writeln!(out, "{q} {r}")?
    }
    writeln!(out, "{}", app.ink.segments().len())?;
    app.ink.write_to(&mut *out)?;
    writeln!(out, "END")
}
fn decode(s: &str) -> Option<App> {
    let (record, ink) = s.strip_suffix("END\n")?.split_once("SOP-INK/1 ")?;
    let mut lines = record.lines();
    if lines.next()? != HEADER {
        return None;
    }
    let mut place = lines.next()?.split_whitespace();
    let location = match place.next()? {
        "parish" => Location::Parish,
        "door" => Location::InnerDoor,
        "dayroom" => Location::Dayroom,
        _ => return None,
    };
    let scout = (place.next()?.parse().ok()?, place.next()?.parse().ok()?);
    if place.next().is_some()
        || !kernel::inside(scout.0, scout.1)
        || (location != Location::Parish && scout != GATE)
    {
        return None;
    }
    let count: usize = lines.next()?.parse().ok()?;
    if !(1..=61).contains(&count) {
        return None;
    }
    let mut observed = BTreeSet::new();
    for _ in 0..count {
        let (q, r) = lines.next()?.split_once(' ')?;
        let h = (q.parse().ok()?, r.parse().ok()?);
        if !kernel::inside(h.0, h.1) || !observed.insert(h) {
            return None;
        }
    }
    if !observed.contains(&scout) || !observed.contains(&GATE) {
        return None;
    }
    let segments: usize = lines.next()?.parse().ok()?;
    if lines.next().is_some() {
        return None;
    }
    let ink = Sketch::decode(&format!("SOP-INK/1 {ink}"))?;
    if ink.segments().len() != segments {
        return None;
    }
    Some(App {
        location,
        survey: Survey { scout, observed },
        ink,
        pan: centre(scout),
        status: "Field book restored. Welcome back.".into(),
        ..App::default()
    })
}
fn load(path: &Path) -> io::Result<App> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(App::default()),
        Err(e) => return Err(e),
    };
    let mut record = String::new();
    file.take(MAX_BYTES + 1).read_to_string(&mut record)?;
    if record.len() as u64 > MAX_BYTES {
        return Err(invalid());
    }
    decode(&record).ok_or_else(invalid)
}
/// Hold the companion lock across load, play and atomic replacement. The lock
/// stays on the same inode when the save itself is replaced.
pub(crate) fn with_scout(
    play: impl FnOnce(&mut App) -> Result<(), Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    let dir = directory()?;
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir)?;
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let lock = options.open(dir.join("scout.lock"))?;
    lock.try_lock()
        .map_err(|e| io::Error::other(format!("Cannot lock the scout save: {e}")))?;
    let path = dir.join("scout.save");
    let mut app = load(&path)?;
    play(&mut app)?;
    private_replace(&path, |out| write(&app, out))?;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}
