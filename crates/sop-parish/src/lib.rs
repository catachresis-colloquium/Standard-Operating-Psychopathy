pub mod kernel;
use std::{
    collections::BTreeSet,
    io::{self, Read, Write},
    path::Path,
};
pub type Hex = (i16, i16);
pub type Point = (i16, i16);
pub const GATE: Hex = (0, 0);
#[derive(Debug, PartialEq)]
pub struct Tile {
    pub hex: Hex,
    pub terrain: &'static str,
    pub height: i16,
    pub road: bool,
    pub name: &'static str,
}
pub fn geography() -> Vec<Tile> {
    include_str!("../data/1974.tsv")
        .lines()
        .map(|line| {
            let mut f = line.split('\t');
            let mut next = || f.next().expect("complete parish row");
            Tile {
                hex: (next().parse().unwrap(), next().parse().unwrap()),
                terrain: next(),
                height: next().parse().unwrap(),
                road: next() == "1",
                name: next(),
            }
        })
        .collect()
}
pub fn centre((q, r): Hex) -> (f32, f32) {
    (
        3f32.sqrt() * 40. * (q as f32 + r as f32 / 2.),
        60. * r as f32,
    )
}
pub fn pick(x: f32, y: f32) -> Option<Hex> {
    if !x.is_finite() || !y.is_finite() || x.abs() > 400. || y.abs() > 320. {
        return None;
    }
    let r = y / 60.;
    let q = x / (40. * 3f32.sqrt()) - r / 2.;
    let s = -q - r;
    let (mut a, mut b, c) = (q.round(), r.round(), s.round());
    if (a - q).abs() > (b - r).abs() && (a - q).abs() > (c - s).abs() {
        a = -b - c
    } else if (b - r).abs() > (c - s).abs() {
        b = -a - c
    }
    let h = (a as i16, b as i16);
    kernel::inside(h.0, h.1).then_some(h)
}
pub fn adjacent(a: Hex, b: Hex) -> bool {
    let q = i32::from(a.0) - i32::from(b.0);
    let r = i32::from(a.1) - i32::from(b.1);
    q.abs().max(r.abs()).max((q + r).abs()) == 1
}
pub struct Survey {
    pub scout: Hex,
    pub observed: BTreeSet<Hex>,
}
impl Default for Survey {
    fn default() -> Self {
        let mut s = Self {
            scout: GATE,
            observed: BTreeSet::new(),
        };
        s.observe();
        s
    }
}
impl Survey {
    fn observe(&mut self) {
        let (q, r) = self.scout;
        for (x, y) in [(0, 0), (1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)] {
            if kernel::inside(q + x, r + y) {
                self.observed.insert((q + x, r + y));
            }
        }
    }
    pub fn walk(&mut self, h: Hex) -> bool {
        if !kernel::inside(h.0, h.1) || !adjacent(self.scout, h) {
            return false;
        }
        self.scout = h;
        self.observe();
        true
    }
}
#[derive(Debug, Default, PartialEq)]
pub struct Sketch {
    segments: Vec<(Point, Point)>,
}
impl Sketch {
    pub fn segments(&self) -> &[(Point, Point)] {
        &self.segments
    }
    pub fn clear(&mut self) {
        self.segments.clear()
    }
    pub fn add(&mut self, a: Point, b: Point) -> bool {
        let valid = |p: Point| pick(p.0.into(), p.1.into()).is_some();
        if kernel::next_ink_len(self.segments.len(), valid(a), valid(b)).is_none() {
            return false;
        }
        self.segments.push((a, b));
        true
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        private_replace(path, |file| self.write_to(file))
    }
    pub fn write_to(&self, mut out: impl Write) -> io::Result<()> {
        writeln!(out, "SOP-INK/1 1974 local-scout")?;
        for &((x, y), (u, v)) in &self.segments {
            writeln!(out, "{x} {y} {u} {v}")?;
        }
        Ok(())
    }
    pub fn load(path: &Path) -> io::Result<Self> {
        let mut buf = String::new();
        std::fs::File::open(path)?
            .take(32769)
            .read_to_string(&mut buf)?;
        Self::decode(&buf)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid local sketch"))
    }
    pub fn decode(s: &str) -> Option<Self> {
        if s.len() > 32768 {
            return None;
        }
        let mut lines = s.lines();
        if lines.next()? != "SOP-INK/1 1974 local-scout" {
            return None;
        }
        let mut sketch = Self::default();
        for l in lines {
            let mut n = l.split_ascii_whitespace().map(str::parse::<i16>);
            let a = (n.next()?.ok()?, n.next()?.ok()?);
            let b = (n.next()?.ok()?, n.next()?.ok()?);
            if n.next().is_some() || !sketch.add(a, b) {
                return None;
            }
        }
        Some(sketch)
    }
}
pub fn private_replace(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let mut tmp = path.to_owned();
    tmp.set_extension(format!("{}.tmp", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    let result = (|| {
        write(&mut file)?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn topology() {
        let map = geography();
        assert_eq!(map.len(), 61);
        assert_eq!(map.iter().map(|t| t.hex).collect::<BTreeSet<_>>().len(), 61);
        for t in &map {
            let (x, y) = centre(t.hex);
            assert_eq!(pick(x, y), Some(t.hex));
        }
        assert!(
            map.iter()
                .any(|t| t.hex == (1, 0) && t.road && t.name == "Sam's Mini-Market")
        );
        assert!(!kernel::inside(i16::MAX, i16::MAX));
        assert_eq!(kernel::zoom(-1), 45);
        assert_eq!(kernel::zoom(300), 260);
    }
    #[test]
    fn ink_is_local() {
        let map = geography();
        let mut scout = Survey::default();
        let mut other = Sketch::default();
        other.add((1, 1), (2, 2));
        let before = other.segments.clone();
        let seen = scout.observed.clone();
        let mut ink = Sketch::default();
        for _ in 0..1024 {
            assert!(ink.add((0, 0), (1, 1)))
        }
        assert!(!ink.add((0, 0), (2, 2)));
        ink.clear();
        assert!(!ink.add((999, 0), (0, 0)));
        assert_eq!(other.segments, before);
        assert_eq!(scout.observed, seen);
        assert_eq!(map, geography());
        assert!(!scout.walk((2, 0)));
        assert!(scout.walk((1, 0)));
        assert!(scout.observed.contains(&(2, 0)));
    }
    #[test]
    fn admission_boundaries_and_malformed_files() {
        for count in [0, 1023, 1024, usize::MAX] {
            for a in [true, false] {
                for b in [true, false] {
                    assert_eq!(
                        kernel::next_ink_len(count, a, b),
                        if count < 1024 && a && b {
                            Some(count + 1)
                        } else {
                            None
                        }
                    );
                }
            }
        }
        for invalid in [
            "SOP-INK/1 1974 other-scout\n0 0 1 1".to_owned(),
            format!("SOP-INK/1 1974 local-scout\n{}", "0 0 1 1\n".repeat(1025)),
            " ".repeat(32769),
        ] {
            assert!(Sketch::decode(&invalid).is_none());
        }
    }
    #[test]
    fn roundtrip() {
        let p = std::env::temp_dir().join(format!("parish-test-{}", std::process::id()));
        let mut s = Sketch::default();
        s.add((-2, 0), (69, 4));
        s.save(&p).unwrap();
        assert_eq!(Sketch::load(&p).unwrap(), s);
        std::fs::remove_file(p).unwrap();
        for bad in [
            "wrong",
            "SOP-INK/1 1974 local-scout\n1 2 3",
            "SOP-INK/1 1974 local-scout\n999 0 1 2",
        ] {
            assert!(Sketch::decode(bad).is_none())
        }
    }
}
