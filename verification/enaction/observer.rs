// SPDX-License-Identifier: MPL-2.0
//! Consumer-side probe, not a new Engine API. Changing an unobserved value
//! is not the same experiment as inserting an unobserved event.
use enaction_trace::{
    BeliefStore, BeliefView, Domain, Mass, Perspective, Revision, Subject, Trace, TraceEvent,
    Trope, TropeId,
};
use sop_ward::Action::*;
use sop_ward::Seat::{Dennis, Margaret};
use sop_ward::{Action, Finding, Receipt, Request, Seat, Session, Spot::Tin, View};

fn play(game: &mut Session, seat: Seat, action: Action) -> View {
    let number = game.view(seat).next;
    assert_eq!(
        game.submit(Request {
            seat,
            number,
            action
        }),
        Ok(Receipt::Applied)
    );
    game.view(seat)
}

fn field(id: u64, bearer: &str, kind: &str) -> Trope {
    Trope {
        id: TropeId(id),
        holders: vec![],
        bearer: bearer.into(),
        about: Some("pantry-key".into()),
        kind: kind.into(),
        domain: Domain::Mechanical,
    }
}

fn event(id: u64, field: &Trope, yes: bool, caused_by: Vec<u64>) -> TraceEvent {
    TraceEvent {
        id,
        tick: id,
        trope: field.id,
        value_milli: if yes { 1000 } else { 0 },
        confidence: None,
        revision: Revision::Assert,
        caused_by,
    }
}

// A deliberately sparse author trace: the key, the posted text, Dennis's
// belief about the TEXT. Not a full game journal or a CAC runner document.
fn run(borrow: bool) -> (BeliefView, View, View) {
    let mut game = Session::new(Default::default());
    play(&mut game, Margaret, Walk);
    let found = Some(Finding::Found(Tin));
    assert_eq!(
        play(&mut game, Margaret, Look(Tin)).cognition.last_search,
        found
    );
    play(&mut game, Margaret, Walk);
    play(&mut game, Margaret, Pin);
    let key = field(10, "kitchen", "behind-tin");
    let scrap = field(11, "board", "note-says-tin");
    let mut trace = Trace {
        events: vec![
            event(1, &key, true, vec![]),
            event(2, &scrap, true, vec![1]),
        ],
        tropes: vec![key.clone(), scrap.clone()],
    };
    let waiting = game.view(Dennis);
    if borrow {
        play(&mut game, Margaret, Walk);
        assert!(play(&mut game, Margaret, Take).cognition.pocket);
        trace.events.push(event(3, &key, false, vec![1]));
    }
    assert_eq!(waiting, game.view(Dennis));
    let dennis = Perspective(vec!["dennis".into()]);
    let mut store = BeliefStore::new();
    let whereabouts = Subject {
        kind: key.kind,
        about: key.about,
    };
    assert_eq!(store.belief(&trace, &dennis, &whereabouts), None);
    // Negative control: registering a subject DECLARES common knowledge.
    // A frozen prior captured too late already contains the secret.
    let mut bad = store.clone();
    bad.register_baseline(&trace, whereabouts.clone(), key.id)
        .unwrap();
    let leaked = bad.belief(&trace, &dennis, &whereabouts).unwrap();
    assert_eq!(leaked.value_milli, if borrow { 0 } else { 1000 });

    let read = play(&mut game, Dennis, Read);
    assert_eq!(read.cognition.last_read, found);
    let text = Subject {
        kind: scrap.kind,
        about: scrap.about,
    };
    // Same observation, tick, perspective, mass and direct cause in both runs.
    store
        .assert_belief(&mut trace, &dennis, &text, 4, 1000, Mass::FULL, vec![2])
        .unwrap();
    trace.validate().unwrap();
    assert_eq!(BeliefStore::rebuild(&trace, &[]), store);
    let memory = store.belief(&trace, &dennis, &text).unwrap();
    assert_eq!(store.belief(&trace, &dennis, &whereabouts), None);
    play(&mut game, Dennis, Walk);
    (memory, read, play(&mut game, Dennis, Look(Tin)))
}

#[test]
fn an_author_trace_reference_is_not_a_seat_cursor() {
    let (a, read_a, look_a) = run(false);
    let (b, read_b, look_b) = run(true);
    assert_eq!((a.value_milli, a.confidence), (b.value_milli, b.confidence));
    // The store correctly retains two different private event IDs. Returning
    // the whole BeliefView, even without its causes, would distinguish runs.
    assert_eq!((a.source, b.source), (Some(3), Some(4)));
    assert_eq!(read_a, read_b);
    assert_eq!(look_a.cognition.last_search, Some(Finding::Found(Tin)));
    assert_eq!(look_b.cognition.last_search, Some(Finding::Empty(Tin)));
    assert_eq!(look_a.cognition.last_read, look_b.cognition.last_read);
}
