//! Author-only input to the Rust ward-preview verifier. Run the rules, not a
//! transcript parser. A tick is an accepted command index; 0 is the opening.
//! Rows are private observations, never a player feed or a save format.
use sop_ward::Action::*;
use sop_ward::Seat::{Dennis, Margaret};
use sop_ward::Spot::{Drawer, Tin};
use sop_ward::{Action, Finding, Opening, Receipt, Request, Seat, Session, Spot, View};

fn act(host: &mut Session, seat: Seat, action: Action) -> View {
    let number = host.view(seat).next;
    assert_eq!(
        host.submit(Request {
            seat,
            number,
            action
        }),
        Ok(Receipt::Applied)
    );
    host.view(seat)
}

fn name(spot: Spot) -> &'static str {
    match spot {
        Tin => "tin",
        Drawer => "drawer",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [key, source] = &args[..] else {
        panic!("expected tin|drawer and copied|checked")
    };
    let opening = Opening {
        key: match key.as_str() {
            "tin" => Tin,
            "drawer" => Drawer,
            _ => panic!("bad key site"),
        },
        len_checks: match source.as_str() {
            "checked" => true,
            "copied" => false,
            _ => panic!("bad report source"),
        },
        ..Opening::default()
    };
    let mut host = Session::new(opening);
    let recalled = host.view(Margaret).cognition.recall.unwrap();
    println!("0 recall {}", name(recalled));
    act(&mut host, Margaret, Walk);
    for place in [recalled, Drawer] {
        let search = act(&mut host, Margaret, Look(place)).cognition.last_search;
        let (outcome, site) = match search.unwrap() {
            Finding::Found(s) => ("found", s),
            Finding::Empty(s) => ("empty", s),
        };
        println!("{} {outcome} {}", host.journal().len(), name(site));
        if matches!(search, Some(Finding::Found(_))) {
            break;
        }
    }
    act(&mut host, Margaret, Walk);
    act(&mut host, Margaret, Pin);
    let Some(Finding::Found(site)) = act(&mut host, Dennis, Read).cognition.last_read else {
        panic!("the morning note was not read")
    };
    println!("{} read {}", host.journal().len(), name(site));
    let heard = act(&mut host, Dennis, Listen);
    assert_eq!(heard.cognition.voices, Some([Finding::Found(site); 2]));
    act(&mut host, Margaret, Walk);
    assert!(act(&mut host, Margaret, Take).cognition.pocket);
    assert_eq!(host.view(Dennis), heard);
    let answer = act(&mut host, Dennis, AskLen).cognition.len_answer.unwrap();
    println!(
        "{} answer {}",
        host.journal().len(),
        if answer { "checked" } else { "copied" }
    );
    assert!(Session::replay(opening, host.journal()).unwrap() == host);
}
