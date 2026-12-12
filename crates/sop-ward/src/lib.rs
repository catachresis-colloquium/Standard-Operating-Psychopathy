//! Day one, Ward 4. The trusted host keeps the opening, ordered inputs and
//! evidence. A client gets a `View`, never a filtered copy of `Session`.
mod kernel;
mod view;

pub use kernel::{SiteLayer, traverse_site_door};
pub use view::{Affect, Cognition, Shared, View};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Margaret,
    Dennis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Dayroom,
    Kitchen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Tin,
    Drawer,
}

/// Scenario data for the host. A remembered place is not a sighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    pub key: Spot,
    pub margaret_recalls: Option<Spot>,
    pub len_checks: bool,
}

impl Default for Opening {
    fn default() -> Self {
        Self {
            key: Spot::Tin,
            margaret_recalls: Some(Spot::Tin),
            len_checks: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Walk,
    Look(Spot),
    Take,
    Pin,
    Read,
    Remove,
    Listen,
    AskLen,
    Unlock,
    Cups,
    Brew,
    Ready,
}

/// `seat` is supplied by a trusted host, NOT by an untrusted client.
/// Sequence numbers are per seat so private actions leave no public gaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub seat: Seat,
    pub number: usize,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    OutOfOrder,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    Applied,
    AlreadyApplied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    Found(Spot),
    Empty(Spot),
}

// One physical key. No state in which two people have it, or where it is
// both in a pocket and in the open lock.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    Hidden(Spot),
    Pocket(Seat),
    InLock,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Observer {
    Resident(Seat),
    Len,
}

// An observation, not a belief or an utterance. One fresh inspection at
// most per accepted input; the private log position is its unique ticket.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Sighting {
    ticket: usize,
    observer: Observer,
    finding: Finding,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Conversation {
    jean: Sighting,
    len: Sighting,
}

impl Conversation {
    fn sightings(self) -> u8 {
        kernel::sightings(self.jean.ticket, self.len.ticket)
    }
}

#[derive(PartialEq, Eq)]
struct Resident {
    room: Room,
    recall: Option<Spot>,
    search: Option<Sighting>,
    read: Option<Sighting>,
    heard: Option<Conversation>,
    len_answer: Option<bool>,
    ready: bool,
    accepted: usize,
    last: Option<Action>,
}

impl Resident {
    fn new(recall: Option<Spot>) -> Self {
        Self {
            room: Room::Dayroom,
            recall,
            search: None,
            read: None,
            heard: None,
            len_answer: None,
            ready: false,
            accepted: 0,
            last: None,
        }
    }
}

/// A single scenario with two small NPC reactions, not a general evidence
/// ledger. Equality here compares even the *private* state and journal.
/// Clients should never hold a session, its journal or a global cursor.
#[derive(PartialEq, Eq)]
pub struct Session {
    residents: [Resident; 2],
    key: Key,
    board: Option<Sighting>,
    voices: Option<Conversation>,
    len_checks: bool,
    phase: u8,
    cups: bool,
    rations: u8,
    journal: Vec<Request>,
}

impl Session {
    pub fn new(opening: Opening) -> Self {
        Self {
            residents: [Resident::new(opening.margaret_recalls), Resident::new(None)],
            key: Key::Hidden(opening.key),
            board: None,
            voices: None,
            len_checks: opening.len_checks,
            phase: 0,
            cups: false,
            rations: 1,
            journal: Vec::new(),
        }
    }

    /// Replay the host's accepted journal. A transport retry is not a
    /// second journal entry. A corrupt prefix never becomes a live session.
    pub fn replay(opening: Opening, log: &[Request]) -> Result<Self, Rejection> {
        let mut session = Self::new(opening);
        for &request in log {
            if session.submit(request)? != Receipt::Applied {
                return Err(Rejection::OutOfOrder);
            }
        }
        Ok(session)
    }

    /// Host only. Never use this log or its length as client catch-up data.
    pub fn journal(&self) -> &[Request] {
        &self.journal
    }

    /// Host diagnostic for the last pair heard by `seat`. Neither an
    /// independence test nor permission to send this count to the seat.
    pub fn sighting_count(&self, seat: Seat) -> Option<u8> {
        self.residents[seat as usize]
            .heard
            .map(Conversation::sightings)
    }

    fn inspect(&self, observer: Observer, spot: Spot) -> Sighting {
        Sighting {
            ticket: self.journal.len(),
            observer,
            finding: if self.key == Key::Hidden(spot) {
                Finding::Found(spot)
            } else {
                Finding::Empty(spot)
            },
        }
    }

    /// Exact retry of this seat's latest accepted command: acknowledge,
    /// don't reapply. Earlier, conflicting or skipped numbers are refused.
    pub fn submit(&mut self, request: Request) -> Result<Receipt, Rejection> {
        let Request {
            seat,
            number,
            action,
        } = request;
        let actor = &self.residents[seat as usize];
        if number == actor.accepted && actor.last == Some(action) {
            return Ok(Receipt::AlreadyApplied);
        }
        if number != actor.accepted + 1 {
            return Err(Rejection::OutOfOrder);
        }
        // The same affordances drive play and validation. Trying a stale
        // lead is *allowed*; discovering an empty spot is new evidence.
        if !self.view(seat).actions.contains(&action) {
            return Err(Rejection::Unavailable);
        }
        self.apply(seat, action);
        let actor = &mut self.residents[seat as usize];
        actor.accepted = number;
        actor.last = Some(action);
        self.journal.push(request);
        Ok(Receipt::Applied)
    }

    fn apply(&mut self, seat: Seat, action: Action) {
        let n = seat as usize;
        let me = &self.residents[n];
        match action {
            Action::Walk => {
                self.residents[n].room = match me.room {
                    Room::Kitchen => Room::Dayroom,
                    Room::Dayroom => Room::Kitchen,
                };
            }
            Action::Look(spot) => {
                self.residents[n].search = Some(self.inspect(Observer::Resident(seat), spot))
            }
            Action::Take => {
                let (spot, _) = me.found().expect("taking requires a personal sighting");
                if self.key == Key::Hidden(spot) {
                    self.key = Key::Pocket(seat);
                } else {
                    self.residents[n].search = Some(self.inspect(Observer::Resident(seat), spot));
                }
            }
            Action::Pin => {
                let (spot, note) = me.found().expect("pinning requires a personal sighting");
                self.board = Some(note);
                // Jean remembers the first scrap. Len follows the latest
                // one or looks for himself. If the author looks again and
                // reposts, two readers can report two different sightings.
                self.voices = Some(Conversation {
                    jean: self.voices.map_or(note, |heard| heard.jean),
                    len: if self.len_checks {
                        self.inspect(Observer::Len, spot)
                    } else {
                        note
                    },
                });
            }
            Action::Remove => self.board = None,
            Action::Read => self.residents[n].read = self.board,
            Action::Listen => {
                self.residents[n].heard = self.voices;
                self.residents[n].len_answer = None;
            }
            Action::AskLen => {
                // About the conversation *this resident* heard, not the
                // current board or the most recent pair of reports.
                self.residents[n].len_answer = me.heard.map(|h| h.len.observer == Observer::Len);
            }
            Action::Unlock => self.key = Key::InLock,
            Action::Cups => self.cups = true,
            Action::Brew => {
                self.rations = kernel::brew(self.rations, self.key == Key::InLock, self.cups)
                    .expect("only an available round may be brewed");
            }
            Action::Ready => {
                self.residents[n].ready = true;
                let next =
                    kernel::advance(self.phase, self.residents[0].ready, self.residents[1].ready);
                if next != self.phase {
                    self.phase = next;
                    for actor in &mut self.residents {
                        actor.ready = false;
                    }
                }
            }
        }
    }
}

impl Resident {
    fn found(&self) -> Option<(Spot, Sighting)> {
        let note = self.search?;
        match note.finding {
            Finding::Found(spot) => Some((spot, note)),
            Finding::Empty(_) => None,
        }
    }
}
