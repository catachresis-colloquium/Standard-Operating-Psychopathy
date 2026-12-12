use sop_ward::Action::*;
use sop_ward::Seat::{Dennis as D, Margaret as M};
use sop_ward::Spot::{Drawer, Tin};
use sop_ward::{Action, Affect, Finding, Opening, Receipt, Rejection, Request, Seat, Session};

fn act(game: &mut Session, seat: Seat, action: Action) -> Request {
    let command = Request {
        seat,
        number: game.view(seat).next,
        action,
    };
    assert_eq!(game.submit(command), Ok(Receipt::Applied), "{command:?}");
    assert_eq!(game.view(M).shared, game.view(D).shared);
    command
}

fn refuse(game: &mut Session, request: Request, reason: Rejection) {
    let before = (game.journal().to_vec(), game.view(M), game.view(D));
    assert_eq!(game.submit(request), Err(reason));
    assert_eq!(
        before,
        (game.journal().to_vec(), game.view(M), game.view(D))
    );
}

const NOTE: [(Seat, Action); 6] = [
    (M, Walk),
    (M, Look(Tin)),
    (M, Walk),
    (M, Pin),
    (D, Read),
    (D, Listen),
];

#[test]
fn two_voices_one_or_two_sightings_until_asked() {
    let mut copied = Session::new(Opening::default());
    let mut checked = Session::new(Opening {
        len_checks: true,
        ..Opening::default()
    });
    for (seat, action) in NOTE
        .into_iter()
        .chain([(D, Listen), (D, Remove), (D, Listen)])
    {
        act(&mut copied, seat, action);
        act(&mut checked, seat, action);
        for s in [M, D] {
            assert_eq!(copied.view(s), checked.view(s));
        }
    }
    // Non-vacuity: the internal evidence really differs.
    assert!(copied != checked);
    assert_eq!(copied.sighting_count(D), Some(1));
    assert_eq!(checked.sighting_count(D), Some(2));
    assert_eq!(
        copied.view(D).cognition.voices,
        Some([Finding::Found(Tin); 2])
    );
    act(&mut copied, D, AskLen);
    act(&mut checked, D, AskLen);
    assert_eq!(copied.view(D).cognition.len_answer, Some(false));
    assert_eq!(checked.view(D).cognition.len_answer, Some(true));
    assert_eq!(copied.view(M), checked.view(M));
}

// The four variants of Resume.agda, realised by actual host commands.
// Same reconnect page, four possible continuations. This exercises two
// distinguishing experiments, not a proof of compactness for the Rust game.
#[test]
fn one_dennis_page_resumes_to_four_distinct_answers() {
    let mut page = None;
    for len_checks in [false, true] {
        for borrowed in [false, true] {
            let opening = Opening {
                len_checks,
                ..Opening::default()
            };
            let mut host = Session::new(opening);
            for (seat, action) in NOTE {
                act(&mut host, seat, action);
            }
            if borrowed {
                act(&mut host, M, Walk);
                act(&mut host, M, Take);
            }
            let mut restored = Session::replay(opening, host.journal()).unwrap();
            assert_eq!(*page.get_or_insert_with(|| host.view(D)), restored.view(D));
            act(&mut restored, D, AskLen);
            assert_eq!(restored.view(D).cognition.len_answer, Some(len_checks));
            act(&mut restored, D, Walk);
            act(&mut restored, D, Look(Tin));
            let finding = if borrowed {
                Finding::Empty(Tin)
            } else {
                Finding::Found(Tin)
            };
            assert_eq!(restored.view(D).cognition.last_search, Some(finding));
            assert_eq!(restored.view(M), host.view(M));
        }
    }
}

// Recovery.still-no-counter: an honest answer to one question need not
// answer a second. The extra inspection here is Margaret's, not Len's.
#[test]
fn two_readers_and_the_same_answer_can_still_have_different_roots() {
    let mut reposted = Session::new(Opening::default());
    let mut refreshed = Session::new(Opening::default());
    for game in [&mut reposted, &mut refreshed] {
        for action in [Walk, Look(Tin), Walk, Pin, Remove] {
            act(game, M, action);
        }
    }
    for action in [Walk, Look(Tin), Walk] {
        act(&mut refreshed, M, action);
    }
    for (seat, action) in [(M, Pin), (D, Read), (D, Listen), (D, AskLen)] {
        act(&mut reposted, seat, action);
        act(&mut refreshed, seat, action);
        assert_eq!(reposted.view(D), refreshed.view(D));
    }
    assert_eq!(refreshed.view(D).cognition.len_answer, Some(false));
    assert_eq!(reposted.sighting_count(D), Some(1));
    assert_eq!(refreshed.sighting_count(D), Some(2));
}

#[test]
fn a_hidden_move_cannot_change_a_note_controls_mood_or_cursor() {
    let mut game = Session::new(Opening::default());
    for (seat, action) in NOTE {
        act(&mut game, seat, action);
    }
    let before = game.view(D);
    act(&mut game, M, Walk);
    act(&mut game, M, Take);
    assert!(game.view(M).cognition.pocket);
    assert_eq!(before, game.view(D));
    act(&mut game, D, Remove);
    assert_eq!(game.view(D).cognition.last_read, Some(Finding::Found(Tin)));
    assert_eq!(game.view(M).cognition.board_occupied, None);
    act(&mut game, D, Walk);
    act(&mut game, D, Look(Tin));
    let now = game.view(D);
    assert_eq!(now.cognition.last_search, Some(Finding::Empty(Tin)));
    assert_eq!(now.affect, Affect::Uneasy);
    assert_eq!(now.cognition.last_read, before.cognition.last_read);
}

#[test]
fn a_stale_take_is_a_real_attempt_not_a_disappearing_button() {
    let mut game = Session::new(Opening::default());
    for s in [M, D] {
        act(&mut game, s, Walk);
        act(&mut game, s, Look(Tin));
    }
    let waiting = game.view(D);
    act(&mut game, M, Take);
    assert_eq!(game.view(D), waiting);
    act(&mut game, D, Take);
    assert!(!game.view(D).cognition.pocket);
    assert_eq!(
        game.view(D).cognition.last_search,
        Some(Finding::Empty(Tin))
    );
    assert!(!game.view(D).actions.contains(&Unlock));
    act(&mut game, M, Unlock);
    assert!(game.view(D).shared.open);
}

#[test]
fn private_memory_is_not_truth_and_a_note_does_not_grant_a_sighting() {
    let mut wrong = Session::new(Opening {
        key: Drawer,
        ..Opening::default()
    });
    let missing = Session::new(Opening {
        margaret_recalls: None,
        ..Opening::default()
    });
    let ordinary = Session::new(Opening::default());
    assert_ne!(missing.view(M), ordinary.view(M));
    assert_eq!(missing.view(D), ordinary.view(D));
    assert_eq!(wrong.view(D), ordinary.view(D));
    assert_eq!(wrong.view(M), ordinary.view(M));
    assert!(!wrong.view(M).actions.contains(&Pin));
    for action in [Walk, Look(Tin), Look(Drawer), Walk, Pin] {
        act(&mut wrong, M, action);
    }
    assert_eq!(wrong.view(D).cognition.last_read, None);
    for action in [Read, Remove] {
        act(&mut wrong, D, action);
    }
    assert_eq!(
        wrong.view(D).cognition.last_read,
        Some(Finding::Found(Drawer))
    );
    assert!(!wrong.view(D).actions.contains(&Pin));
}

#[test]
fn a_real_check_can_contradict_the_board() {
    let mut game = Session::new(Opening {
        len_checks: true,
        ..Opening::default()
    });
    for action in [Walk, Look(Tin), Take, Walk, Pin] {
        act(&mut game, M, action);
    }
    act(&mut game, D, Listen);
    assert_eq!(
        game.view(D).cognition.voices,
        Some([Finding::Found(Tin), Finding::Empty(Tin)])
    );
    assert!(!game.view(D).shared.open);
}

#[test]
fn reposting_does_not_rewrite_the_conversation_dennis_remembers() {
    let mut game = Session::new(Opening {
        len_checks: true,
        ..Opening::default()
    });
    for (seat, action) in NOTE {
        act(&mut game, seat, action);
    }
    act(&mut game, D, AskLen);
    let old_page = game.view(D);
    // Same note reposted; Len's second look, but not his first, finds nothing.
    for action in [Remove, Walk, Take, Walk, Pin] {
        act(&mut game, M, action);
    }
    assert_eq!(old_page, game.view(D));
    act(&mut game, D, Listen);
    let refreshed = game.view(D).cognition;
    assert_eq!(refreshed.len_answer, None);
    assert_eq!(refreshed.last_read, old_page.cognition.last_read);
    assert_eq!(
        refreshed.voices,
        Some([Finding::Found(Tin), Finding::Empty(Tin)])
    );
}

#[test]
fn sticky_readiness_and_retry_after_phase_change() {
    let mut game = Session::new(Opening::default());
    for phase in 0..3 {
        let a = act(&mut game, D, Ready);
        assert_eq!(game.view(D).shared.phase, phase);
        assert!(game.view(D).actions.is_empty());
        assert_eq!(game.submit(a), Ok(Receipt::AlreadyApplied));
        let b = act(&mut game, M, Ready);
        assert_eq!(game.submit(b), Ok(Receipt::AlreadyApplied));
        assert_eq!(game.view(M).shared.phase, phase + 1);
        assert!(!game.view(M).ready && !game.view(D).ready);
    }
    assert!(game.view(M).actions.is_empty());
    refuse(
        &mut game,
        Request {
            seat: D,
            number: 4,
            action: Ready,
        },
        Rejection::Unavailable,
    );
}

#[test]
fn refuses_invented_actions_gaps_and_reused_ids_without_mutation() {
    let mut game = Session::new(Opening::default());
    for action in [Take, Pin, Unlock, Brew, AskLen, Read, Cups] {
        refuse(
            &mut game,
            Request {
                seat: D,
                number: 1,
                action,
            },
            Rejection::Unavailable,
        );
    }
    for number in [0, 2, usize::MAX] {
        refuse(
            &mut game,
            Request {
                seat: D,
                number,
                action: Walk,
            },
            Rejection::OutOfOrder,
        );
    }
    let a = act(&mut game, D, Walk);
    refuse(
        &mut game,
        Request {
            action: Look(Tin),
            ..a
        },
        Rejection::OutOfOrder,
    );
    let b = act(&mut game, D, Look(Tin));
    refuse(&mut game, a, Rejection::OutOfOrder);
    assert!(Session::replay(Opening::default(), &[a, a]).is_err());
    assert!(Session::replay(Opening::default(), &[b, a]).is_err());
}

#[test]
fn every_prefix_resumes_to_the_same_two_views_and_one_round() {
    for len_checks in [true, false] {
        let opening = Opening {
            len_checks,
            ..Opening::default()
        };
        let mut original = Session::new(opening);
        for (seat, action) in NOTE.into_iter().chain([
            (M, Walk),
            (M, Take),
            (D, AskLen),
            (D, Walk),
            (M, Unlock),
            (M, Walk),
            (M, Cups),
        ]) {
            act(&mut original, seat, action);
        }
        let round = act(&mut original, D, Brew);
        assert_eq!(original.submit(round), Ok(Receipt::AlreadyApplied));
        assert!(original.view(D).shared.tea);
        assert_eq!(original.view(M).affect, Affect::Relieved);
        refuse(
            &mut original,
            Request {
                number: round.number + 1,
                ..round
            },
            Rejection::Unavailable,
        );
        act(&mut original, M, Ready);
        act(&mut original, D, Ready);
        let log = original.journal();
        for i in 0..=log.len() {
            let mut restored = Session::replay(opening, &log[..i]).unwrap();
            for &cmd in &log[i..] {
                assert_eq!(restored.submit(cmd), Ok(Receipt::Applied));
            }
            assert!(restored == original, "private state after resuming at {i}");
            assert_eq!(restored.journal(), log);
            for s in [M, D] {
                assert_eq!(restored.view(s), original.view(s));
                assert_eq!(restored.sighting_count(s), original.sighting_count(s));
            }
        }
    }
}
