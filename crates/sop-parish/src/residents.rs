use crate::{App, Location, shift::Fire};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Resident {
    Dennis,
    Margaret,
}
impl Resident {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Dennis => "Dennis",
            Self::Margaret => "Margaret",
        }
    }
    fn index(self) -> usize {
        match self {
            Self::Dennis => 0,
            Self::Margaret => 1,
        }
    }
}

// Milliseconds along the same path in both directions, including pickup and set-down.
pub(crate) const DURATION: u16 = 2400;
#[derive(Clone, Copy)]
pub(crate) struct Crossing {
    pub(crate) resident: Resident,
    pub(crate) from: Location,
    pub(crate) elapsed: u16,
}
impl Crossing {
    pub(crate) fn destination(self) -> Location {
        if self.from == Location::Kitchen {
            Location::Dayroom
        } else {
            Location::Kitchen
        }
    }
}

#[derive(Default)]
pub(crate) struct Household {
    pub(crate) seat: Option<Resident>,
    rooms: [Option<Location>; 2],
    pub(crate) crossing: Option<Crossing>,
}
impl Household {
    pub(crate) fn room(&self, r: Resident, scheduled: Location) -> Location {
        self.rooms[r.index()].unwrap_or(scheduled)
    }
    pub(crate) fn start(&mut self, resident: Resident, from: Location) {
        self.rooms[resident.index()] = Some(from);
        self.crossing = Some(Crossing {
            resident,
            from,
            elapsed: 0,
        });
    }
    pub(crate) fn animate(&mut self, dt: u16) {
        let Some(c) = &mut self.crossing else { return };
        c.elapsed = c.elapsed.saturating_add(dt);
        if c.elapsed >= DURATION {
            self.rooms[c.resident.index()] = Some(c.destination());
            self.crossing = None;
        }
    }
    pub(crate) fn record(&self) -> String {
        fn room(r: Option<Location>) -> &'static str {
            match r {
                Some(Location::Kitchen) => "kitchen",
                Some(Location::Dayroom) => "dayroom",
                _ => "-",
            }
        }
        format!(
            "RESIDENTS/1 {} {} {} {} {}",
            self.seat.map_or("scout", Resident::name),
            room(self.rooms[0]),
            room(self.rooms[1]),
            self.crossing.map_or("-", |c| c.resident.name()),
            self.crossing.map_or(0, |c| c.elapsed)
        )
    }
    pub(crate) fn decode(line: &str) -> Option<Self> {
        fn who(s: &str) -> Option<Resident> {
            match s {
                "Dennis" => Some(Resident::Dennis),
                "Margaret" => Some(Resident::Margaret),
                _ => None,
            }
        }
        fn room(s: &str) -> Option<Option<Location>> {
            match s {
                "-" => Some(None),
                "kitchen" => Some(Some(Location::Kitchen)),
                "dayroom" => Some(Some(Location::Dayroom)),
                _ => None,
            }
        }
        let words: Vec<_> = line.split_ascii_whitespace().collect();
        let ["RESIDENTS/1", seat, d, m, mover, ms] = words[..] else {
            return None;
        };
        let seat = if seat == "scout" {
            None
        } else {
            Some(who(seat)?)
        };
        let rooms = [room(d)?, room(m)?];
        let elapsed = ms.parse::<u16>().ok()?;
        let crossing = if mover == "-" {
            if elapsed != 0 {
                return None;
            }
            None
        } else {
            let resident = who(mover)?;
            if elapsed >= DURATION {
                return None;
            }
            Some(Crossing {
                resident,
                from: rooms[resident.index()]?,
                elapsed,
            })
        };
        Some(Self {
            seat,
            rooms,
            crossing,
        })
    }
}
impl App {
    pub(crate) fn resident_seat(&self) -> Option<Resident> {
        self.shift.as_ref()?.household.seat
    }
    pub(crate) fn select_seat(&mut self, seat: Option<Resident>) {
        if self.location == Location::Parish {
            if let Some(s) = &mut self.shift {
                s.household.seat = seat;
            }
        }
    }
    pub(crate) fn walk_resident(&mut self) {
        let Some(s) = &mut self.shift else { return };
        let Some(r) = s.household.seat else { return };
        if self.location != Location::Parish
            || s.household.crossing.is_some()
            || s.fire() != Fire::Quiet
        {
            return;
        }
        let from = s.resident_room(r);
        s.advance(true);
        if s.fire() == Fire::Quiet {
            s.household.start(r, from);
        }
    }
}
