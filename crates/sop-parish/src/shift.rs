use crate::{
    App, Location,
    residents::{Household, Resident},
};
use sop_parish::Hex;

pub(crate) const SAMS: Hex = (1, 0);
const CLOSING: u8 = 6;
const LAST_BELL: u8 = 95;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Fire {
    Quiet,
    Alarm,
    Smoke,
    Wing,
    Hospital,
}

impl Fire {
    pub(crate) fn sight(self) -> &'static str {
        match self {
            Self::Quiet | Self::Alarm => "",
            Self::Smoke => "A dark plume rises above St Gabriel's.",
            Self::Wing => "One wing is burning beyond the parish roofs.",
            Self::Hospital => "Flames stretch across the hospital skyline.",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Assignment {
    #[default]
    Company,
    Cups,
}

#[derive(Default)]
pub(crate) struct Shift {
    pub(crate) household: Household,
    tick: u8,
    incident_possible: bool,
    away_steps: u8,
    fire_report: bool,
    assignment: Assignment,
    tea: bool,
    returned: bool,
    visited_sams: bool,
    dennis_heard: Option<u8>,
    margaret_heard: Option<u8>,
    pub(crate) ended: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Company,
    Cups,
    Wait,
    Collect,
    Kitchen,
    Dennis,
    Margaret,
    Finish,
    Again,
}

impl Shift {
    pub(crate) fn new() -> Self {
        use std::hash::{BuildHasher, RandomState};
        let incident_possible = RandomState::new().hash_one("first shift") & 1 == 0;
        Self {
            incident_possible,
            ..Self::default()
        }
    }

    pub(crate) fn fire(&self) -> Fire {
        if !self.incident_possible {
            return Fire::Quiet;
        }
        match self.away_steps {
            0..=4 => Fire::Quiet,
            5 => Fire::Alarm,
            6..=7 => Fire::Smoke,
            8..=9 => Fire::Wing,
            _ => Fire::Hospital,
        }
    }

    pub(crate) fn muster_scene(&self) -> &'static str {
        match self.fire() {
            Fire::Alarm => "The bell rings. Residents gather by the gate.",
            Fire::Smoke => "Smoke hangs over the ward. The gate is shut.",
            Fire::Wing => "One wing is burning. Everyone here waits outside.",
            Fire::Hospital => "The hospital is lost. Handover is at the muster point.",
            Fire::Quiet => "",
        }
    }

    pub(crate) fn clock(&self) -> String {
        format!("{:02}:{:02}", 8 + self.tick / 6, (self.tick % 6) * 10)
    }

    pub(crate) fn leave_ward(&mut self) {
        self.away_steps = 0;
    }

    pub(crate) fn advance(&mut self, outside: bool) {
        if outside {
            self.away_steps = (self.away_steps + 1).min(10);
        }
        self.tick = (self.tick + 1).min(LAST_BELL);
        if self.fire() != Fire::Quiet {
            self.household.animate(crate::residents::DURATION);
        }
    }

    fn urn_ready(&self) -> u8 {
        match self.assignment {
            Assignment::Company => 4,
            Assignment::Cups => 3,
        }
    }

    pub(crate) fn resident_room(&self, resident: Resident) -> Location {
        let scheduled = match resident {
            Resident::Dennis if self.tick > 0 => Location::Kitchen,
            Resident::Margaret
                if self.assignment == Assignment::Cups && (1..3).contains(&self.tick) =>
            {
                Location::Kitchen
            }
            _ => Location::Dayroom,
        };
        self.household.room(resident, scheduled)
    }
    pub(crate) fn dennis_room(&self) -> Location {
        self.resident_room(Resident::Dennis)
    }
    pub(crate) fn margaret_room(&self) -> Location {
        self.resident_room(Resident::Margaret)
    }

    pub(crate) fn kitchen_scene(&self) -> &'static str {
        if self.tick < 2 {
            "The biscuit tin is open. The urn is cold."
        } else if self.tick < self.urn_ready() {
            "A brass key lies by the warming urn."
        } else {
            "The urn is steaming. A brass key lies beside it."
        }
    }

    fn dennis_says(&self, when: u8) -> &'static str {
        match when {
            0 | 1 => "Dennis: I'll check the tin before I fill the urn.",
            2 => "Dennis: Found the pantry key in the tin. It's by the urn.",
            n if n >= self.urn_ready() => {
                "Dennis: Key was in the tin. Left it by the urn when it boiled."
            }
            _ => "Dennis: Key's beside the urn. Still waiting for it to boil.",
        }
    }

    fn margaret_says(&self, when: u8) -> &'static str {
        match (self.assignment, when) {
            (_, 0) => "Margaret: I last saw the key in the tin.",
            (Assignment::Company, _) => "Margaret: I sat with her. She stopped watching the door.",
            (Assignment::Cups, 1 | 2) => "Margaret: Once the cups are out, I'll go back to her.",
            (Assignment::Cups, _) => {
                "Margaret: I took the cups. When I got back she was still waiting."
            }
        }
    }

    pub(crate) fn heard(&self) -> impl Iterator<Item = &'static str> {
        [
            self.dennis_heard.map(|n| self.dennis_says(n)),
            self.margaret_heard.map(|n| self.margaret_says(n)),
            self.fire_report
                .then_some("Dennis: I had a mishap in the kitchen. I rang the bell."),
        ]
        .into_iter()
        .flatten()
    }

    pub(crate) fn cue(&self, room: Location, hex: Hex) -> &'static str {
        if self.ended {
            return "Shift handed over. N  Start another morning";
        }
        match room {
            Location::Parish if self.fire() >= Fire::Smoke && hex == sop_parish::GATE => {
                "E  Join the residents outside at the muster point."
            }
            Location::Parish if hex == SAMS && self.tea => {
                "Tea in your bag. Walk west to the gate."
            }
            Location::Parish if hex == SAMS && self.tick < CLOSING => {
                "B  Collect the tea at Sam's counter"
            }
            Location::Parish if hex == SAMS => "Sam's shutter is down. Return to the ward.",
            Location::Parish if self.tea => "Tea in your bag. E at the gate to go inside.",
            Location::Parish => "Sam's (1,0) closes at 09:00. Click a neighbour.",
            Location::Muster => "D  Ask Dennis    M  Ask Margaret    H  Sign handover",
            Location::Kitchen if self.dennis_room() != Location::Kitchen => "R  Back to dayroom",
            Location::Kitchen => "D  Ask Dennis     R  Back to dayroom",
            Location::Dayroom if self.tick == 0 => {
                "1  Ask Margaret to sit with her    2  Ask her to take cups"
            }
            Location::Dayroom if self.returned && self.dennis_room() == Location::Dayroom => {
                "D  Ask Dennis    R  Kitchen    H  Sign handover"
            }
            Location::Dayroom if self.returned => {
                "M  Ask Margaret    R  Kitchen    H  Sign handover"
            }
            _ => "E  Parish gate    R  Kitchen    Space  Wait ten minutes",
        }
    }

    pub(crate) fn dayroom_scene(&self) -> &'static str {
        if self.tick == 0 {
            "The urn is cold. A resident asks for company."
        } else if self.margaret_room() == Location::Kitchen {
            "The resident on the bench keeps watching the door."
        } else {
            "Margaret is sitting beside the resident on the bench."
        }
    }

    pub(crate) fn valid_place(&self, place: Location, scout: Hex) -> bool {
        if (self.household.seat.is_some() || self.household.crossing.is_some())
            && place != Location::Parish
        {
            return false;
        }
        if self.fire() != Fire::Quiet && self.household.crossing.is_some() {
            return false;
        }
        if self.tick == 0 && place != Location::Dayroom {
            return false;
        }
        if self.ended && !matches!(place, Location::Muster | Location::Dayroom) {
            return false;
        }
        if self.fire_report && place != Location::Muster {
            return false;
        }
        if place == Location::Muster {
            return self.fire() != Fire::Quiet;
        }
        if place != Location::Parish && self.fire() != Fire::Quiet {
            return false;
        }
        if place == Location::Parish && scout == SAMS && !self.visited_sams {
            return false;
        }
        true
    }

    pub(crate) fn errand(&self) -> &'static str {
        if self.tea && self.returned {
            "Tea collected and brought home."
        } else if self.tea {
            "Tea collected at Sam's."
        } else {
            "Sam's tea is still outstanding."
        }
    }

    // Only the field-book entries the scout has actually heard are released.
    pub(crate) fn record(&self) -> String {
        format!(
            "SOP-SHIFT/1 {} {} {} {} {} {} {} {} {} {} {}",
            self.tick,
            self.assignment as u8,
            self.tea as u8,
            self.visited_sams as u8,
            self.returned as u8,
            self.dennis_heard.map_or(0, |t| t + 1),
            self.margaret_heard.map_or(0, |t| t + 1),
            self.ended as u8,
            self.incident_possible as u8,
            self.away_steps,
            self.fire_report as u8
        )
    }

    pub(crate) fn decode(line: &str) -> Option<Self> {
        let words: Vec<_> = line
            .strip_prefix("SOP-SHIFT/1 ")?
            .split_whitespace()
            .map(str::parse::<u8>)
            .collect::<Result<_, _>>()
            .ok()?;
        let [
            tick,
            assignment,
            tea,
            visited,
            returned,
            d,
            m,
            ended,
            incident,
            away_steps,
            fire_report,
        ] = words[..]
        else {
            return None;
        };
        if away_steps > tick
            || away_steps > 10
            || (fire_report == 1 && (incident == 0 || away_steps < 5))
            || tick > LAST_BELL
            || [
                assignment,
                tea,
                visited,
                returned,
                ended,
                incident,
                fire_report,
            ]
            .into_iter()
            .any(|n| n > 1)
            || ((tea == 1 || returned == 1) && visited == 0)
            || d > tick + 1
            || m > tick + 1
            || (ended == 1 && returned == 0 && (incident == 0 || away_steps < 5))
        {
            return None;
        }
        Some(Self {
            household: Household::default(),
            tick,
            incident_possible: incident == 1,
            away_steps,
            fire_report: fire_report == 1,
            assignment: if assignment == 0 {
                Assignment::Company
            } else {
                Assignment::Cups
            },
            tea: tea == 1,
            visited_sams: visited == 1,
            returned: returned == 1,
            dennis_heard: d.checked_sub(1),
            margaret_heard: m.checked_sub(1),
            ended: ended == 1,
        })
    }
}

impl App {
    pub(crate) fn shift_done(&self) -> bool {
        self.shift.as_ref().is_some_and(|s| s.ended)
    }

    pub(crate) fn time_passes(&mut self) {
        if let Some(s) = &mut self.shift {
            s.advance(self.location == Location::Parish);
        }
    }

    pub(crate) fn act(&mut self, action: Action) {
        use Action::*;
        let Some(s) = &mut self.shift else { return };
        if s.household.seat.is_some() {
            return;
        }
        if s.ended {
            if matches!(action, Again) {
                *self = App::first_shift();
            }
            return;
        }
        self.status = match action {
            Company | Cups if s.tick == 0 && self.location == Location::Dayroom => {
                s.assignment = if matches!(action, Company) {
                    Assignment::Company
                } else {
                    Assignment::Cups
                };
                if s.assignment == Assignment::Company {
                    "Margaret: I'll sit with her. Dennis can manage the urn."
                } else {
                    "Margaret: I'll take the cups, then I'm going back to her."
                }
            }
            Company | Cups => "The morning jobs are already under way.",
            Wait => {
                s.advance(self.location == Location::Parish);
                "You wait for the next bell."
            }
            Collect if self.location != Location::Parish || self.survey.scout != SAMS => {
                "The tea is at Sam's Mini-Market."
            }
            Collect if s.tea => "You already collected the tea.",
            Collect if s.tick >= CLOSING => "Sam's has shut for the morning.",
            Collect => {
                s.tea = true;
                s.returned = false;
                s.advance(self.location == Location::Parish);
                "Sam hands you the ward's packet of tea."
            }
            Kitchen
                if matches!(
                    self.location,
                    Location::Dayroom | Location::InnerDoor | Location::Kitchen
                ) =>
            {
                self.location = if self.location == Location::Kitchen {
                    Location::Dayroom
                } else {
                    Location::Kitchen
                };
                s.advance(self.location == Location::Parish);
                if self.location == Location::Kitchen {
                    "You walk into the kitchen."
                } else {
                    "You return to the dayroom."
                }
            }
            Dennis if self.location == Location::Muster => {
                s.fire_report = true;
                "Dennis: I had a mishap in the kitchen. I rang the bell."
            }
            Dennis if self.location == s.dennis_room() => {
                s.dennis_heard = Some(s.tick);
                s.dennis_says(s.tick)
            }
            Margaret if self.location == s.margaret_room() || self.location == Location::Muster => {
                s.margaret_heard = Some(s.tick);
                s.margaret_says(s.tick)
            }
            Finish
                if (self.location == Location::Dayroom && s.returned)
                    || self.location == Location::Muster =>
            {
                s.ended = true;
                "Morning handed over."
            }
            Finish => "Return from Sam's and sign in the dayroom.",
            Again => "Finish the current morning first.",
            Kitchen | Dennis | Margaret => "You need to be in the same room.",
        }
        .into()
    }

    pub(crate) fn first_shift() -> Self {
        Self {
            shift: Some(Shift::new()),
            status: "Sam has set aside tea until 09:00. Margaret offers to stay with the resident."
                .into(),
            ..Self::default()
        }
    }

    pub(crate) fn visited_shop(&mut self) {
        if let Some(s) = &mut self.shift {
            s.visited_sams = true;
        }
    }

    pub(crate) fn arrived_home(&mut self) {
        if let Some(s) = &mut self.shift {
            s.returned |= s.visited_sams;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Frame;
    use sop_parish::{GATE, centre};

    fn outing(incident: bool, plan: Action) -> App {
        let mut a = App::first_shift();
        a.shift.as_mut().unwrap().incident_possible = incident;
        a.act(plan);
        a.use_gate();
        a.use_gate();
        a.move_at(centre(SAMS));
        a
    }

    #[test]
    fn one_clock_drives_both_jobs_but_outside_views_only_release_local_information() {
        let mut a = outing(false, Action::Company);
        let mut b = outing(true, Action::Cups);
        assert_eq!(a.shift.as_ref().unwrap().urn_ready(), 4);
        assert_eq!(b.shift.as_ref().unwrap().urn_ready(), 3);
        let mut f = Frame::new();
        let mut g = Frame::new();
        for game in [&mut a, &mut b] {
            game.act(Action::Dennis);
            game.act(Action::Margaret);
        }
        f.draw(&a);
        g.draw(&b);
        assert_eq!(f.0, g.0);
        assert_eq!(a.shift.as_ref().unwrap().heard().count(), 0);
        for game in [&mut a, &mut b] {
            game.act(Action::Collect);
            game.move_at(centre(GATE));
            game.use_gate();
            game.ward_click((160., 395.));
            game.act(Action::Margaret);
            game.act(Action::Kitchen);
            game.act(Action::Dennis);
        }
        assert!(
            a.shift
                .as_ref()
                .unwrap()
                .heard()
                .any(|s| s.contains("sat with her"))
        );
        assert!(
            b.shift
                .as_ref()
                .unwrap()
                .heard()
                .any(|s| s.contains("still waiting"))
        );
        assert!(
            a.shift
                .as_ref()
                .unwrap()
                .heard()
                .any(|s| s.contains("Key was in the tin"))
        );
    }

    #[test]
    fn lingering_can_lose_a_wing_or_the_hospital_and_early_return_spares_it() {
        for (incident, waits, location, fire) in [
            (true, 0, Location::InnerDoor, Fire::Quiet),
            (true, 4, Location::Muster, Fire::Smoke),
            (true, 5, Location::Muster, Fire::Wing),
            (true, 7, Location::Muster, Fire::Hospital),
            (false, 12, Location::InnerDoor, Fire::Quiet),
        ] {
            let mut a = outing(incident, Action::Company);
            for _ in 0..waits {
                a.act(Action::Wait);
            }
            a.move_at(centre(GATE));
            a.use_gate();
            assert_eq!(a.location, location);
            assert!(a.shift.as_ref().unwrap().fire() == fire);
            if location == Location::Muster {
                a.act(Action::Kitchen);
                a.use_gate();
                a.ward_click((160., 395.));
                assert_eq!(a.location, Location::Muster);
                a.act(Action::Dennis);
                a.act(Action::Finish);
                assert!(a.shift_done());
                assert!(
                    a.shift
                        .as_ref()
                        .unwrap()
                        .heard()
                        .any(|s| s.contains("rang the bell"))
                );
            }
        }
    }
}
