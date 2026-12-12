use crate::{Action, Finding, Key, Room, Seat, Session, Spot};

/// Both rooms overlook the pantry door and serving hatch. Only these
/// readouts are common; the position of a hidden key is not one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shared {
    pub phase: u8,
    pub open: bool,
    pub cups: bool,
    pub tea: bool,
}

/// Memories are separate from the current state of the board, the physical
/// key and the NPCs' private grounds. Two voices do not imply two sightings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cognition {
    pub room: Room,
    pub pocket: bool,
    pub recall: Option<Spot>,
    pub last_search: Option<Finding>,
    pub board_occupied: Option<bool>,
    pub last_read: Option<Finding>,
    pub voices: Option<[Finding; 2]>,
    pub len_answer: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Affect {
    Expectant,
    Uneasy,
    Relieved,
}

/// The entire candidate payload, including available controls and cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub seat: Seat,
    pub next: usize,
    pub ready: bool,
    pub shared: Shared,
    pub cognition: Cognition,
    pub actions: Vec<Action>,
    pub affect: Affect,
}

impl Session {
    pub fn view(&self, seat: Seat) -> View {
        let me = &self.residents[seat as usize];
        let shared = Shared {
            phase: self.phase,
            open: self.key == Key::InLock,
            cups: self.cups,
            tea: self.rations == 0,
        };
        let cognition = Cognition {
            room: me.room,
            pocket: self.key == Key::Pocket(seat),
            recall: me.recall,
            last_search: me.search.map(|s| s.finding),
            board_occupied: crate::kernel::visible_board(
                me.room == Room::Dayroom,
                self.board.is_some(),
            ),
            last_read: me.read.map(|s| s.finding),
            voices: me.heard.map(|h| [h.jean.finding, h.len.finding]),
            len_answer: me.len_answer,
        };
        let affect = if shared.tea {
            Affect::Relieved
        } else if matches!(cognition.last_search, Some(Finding::Empty(_))) {
            Affect::Uneasy
        } else {
            Affect::Expectant
        };
        View {
            seat,
            next: me.accepted + 1,
            ready: me.ready,
            shared,
            cognition,
            actions: offers(seat, me.ready, shared, cognition),
            affect,
        }
    }
}

// No &Session argument: even a greyed-out button must not be a key detector.
fn offers(seat: Seat, ready: bool, shared: Shared, mind: Cognition) -> Vec<Action> {
    if ready || shared.phase == 3 {
        return vec![];
    }
    let mut actions = vec![Action::Walk];
    let found = matches!(mind.last_search, Some(Finding::Found(_)));
    match mind.room {
        Room::Kitchen => {
            if !shared.open && !mind.pocket {
                actions.extend([Action::Look(Spot::Tin), Action::Look(Spot::Drawer)]);
                if found {
                    actions.push(Action::Take);
                }
            }
            if mind.pocket {
                actions.push(Action::Unlock);
            }
            if seat == Seat::Dennis && shared.open && shared.cups && !shared.tea {
                actions.push(Action::Brew);
            }
        }
        Room::Dayroom => {
            if mind.board_occupied == Some(true) {
                actions.extend([Action::Read, Action::Remove]);
            } else if found {
                actions.push(Action::Pin);
            }
            actions.push(Action::Listen);
            if mind.voices.is_some() {
                actions.push(Action::AskLen);
            }
            if seat == Seat::Margaret && !shared.cups {
                actions.push(Action::Cups);
            }
        }
    }
    actions.push(Action::Ready);
    actions
}
