//! Trusted local console. An operator can select either resident. This is
//! not a network listener, an authentication mechanism or a release client.
mod worker;
use sop_ward::{
    Action, Affect, Finding, Opening, Receipt, Request, Room, Seat, Session, Spot, View,
};
use std::io::{self, BufRead, IsTerminal, Write};

const HELP: &str = "St Gabriel’s  /  Ward 4  /  Day one: No tea left
The trolley hasn’t come. There’s no answer from the nurses’ station.
One of you knows the tea round. The other knows how to work the urn.

Local rehearsal: m for Margaret, d for Dennis. Type a seat to see its view,
or a seat and a listed action, e.g. m walk. Walk between kitchen and dayroom.
Read a note, listen to Jean and Len, or ask Len about his last tip.
Ready waits for the other resident. Both ready at night ends the day.
Type quit to leave.";

const ACTIONS: &[(&str, Action)] = &[
    ("walk", Action::Walk),
    ("tin", Action::Look(Spot::Tin)),
    ("drawer", Action::Look(Spot::Drawer)),
    ("take", Action::Take),
    ("pin", Action::Pin),
    ("read", Action::Read),
    ("remove", Action::Remove),
    ("listen", Action::Listen),
    ("ask", Action::AskLen),
    ("unlock", Action::Unlock),
    ("cups", Action::Cups),
    ("brew", Action::Brew),
    ("ready", Action::Ready),
];

fn place(spot: Spot) -> &'static str {
    match spot {
        Spot::Tin => "behind the biscuit tin",
        Spot::Drawer => "in the cutlery drawer",
    }
}

fn finding(finding: Finding) -> String {
    match finding {
        Finding::Found(spot) => format!("The key was {}.", place(spot)),
        Finding::Empty(spot) => format!("No key {}.", place(spot)),
    }
}

// The console renderer cannot inspect the host log, the other resident,
// the key's position or the hidden route by which testimony arrived.
fn render(view: &View) -> String {
    let mind = view.cognition;
    let public = view.shared;
    let phase = ["Morning", "Afternoon", "Night", "Lights out"][public.phase as usize];
    let door = if public.open { "open" } else { "locked" };
    let tray = if public.tea {
        "tea served"
    } else if public.cups {
        "cups laid out"
    } else {
        "empty tray"
    };
    let mut lines = vec![
        format!(
            "{phase} · {:?} · {:?} · next {}",
            view.seat, mind.room, view.next
        ),
        format!("Pantry {door}. Serving hatch: {tray}."),
        match view.affect {
            Affect::Expectant => "The clock ticks. Somebody ought to put the kettle on.",
            Affect::Uneasy => "The hum of the strip light is getting on your nerves.",
            Affect::Relieved => "Steam fogs the glass. For once the ward smells like home.",
        }
        .into(),
    ];
    if let Some(spot) = mind.recall {
        lines.push(format!(
            "You remember staff leaving the key {}.",
            place(spot)
        ));
    }
    if let Some(search) = mind.last_search {
        lines.push(format!("Your last search: {}", finding(search)));
    }
    if mind.pocket {
        lines.push("The pantry key is in your pocket.".into());
    }
    if let Some(pinned) = mind.board_occupied {
        lines.push(
            if pinned {
                "A scrap of paper is pinned up."
            } else {
                "The board is bare."
            }
            .into(),
        );
    }
    if let Some(note) = mind.last_read {
        lines.push(format!("You remember reading: “{}”", finding(note)));
    }
    if let Some([jean, len]) = mind.voices {
        lines.push(format!(
            "Jean: “{}”  Len: “{}”",
            finding(jean),
            finding(len)
        ));
    } else if mind.room == Room::Dayroom {
        lines.push("Jean and Len are by the radiator.".into());
    }
    if let Some(first_hand) = mind.len_answer {
        lines.push(
            if first_hand {
                "Len: “I looked myself.”"
            } else {
                "Len: “Me? No. I read it on the board.”"
            }
            .into(),
        );
    }
    if public.phase == 3 {
        lines.push(
            if public.tea {
                "Four empty cups. Still no sign of the staff."
            } else {
                "Nobody had tea today."
            }
            .into(),
        );
    } else if view.ready {
        lines.push("Waiting for the other resident.".into());
    } else {
        let choices: Vec<_> = ACTIONS
            .iter()
            .filter(|(_, a)| view.actions.contains(a))
            .map(|(s, _)| *s)
            .collect();
        lines.push(format!("Actions: {}", choices.join(" · ")));
    }
    lines.join("\n")
}

fn dispatch(
    game: &mut Session,
    line: &str,
    numbered: bool,
) -> Result<(Option<Receipt>, View), &'static str> {
    let mut words = line.split_whitespace();
    let seat = match words.next() {
        Some("m") => Seat::Margaret,
        Some("d") => Seat::Dennis,
        _ => return Err("Choose m or d."),
    };
    let Some(word) = words.next() else {
        return Ok((None, game.view(seat)));
    };
    let (number, command) = match words.next() {
        Some(command) => (
            word.parse().map_err(|_| "Expected a request number.")?,
            command,
        ),
        None if numbered => return Err("Missing request number."),
        None => (game.view(seat).next, word),
    };
    if words.next().is_some() {
        return Err("One action at a time.");
    }
    let &(_, action) = ACTIONS
        .iter()
        .find(|(name, _)| *name == command)
        .ok_or("Unknown action.")?;
    let receipt = game
        .submit(Request {
            seat,
            number,
            action,
        })
        .map_err(|_| "Not available. Check your view and request number.")?;
    Ok((Some(receipt), game.view(seat)))
}

fn main() -> io::Result<()> {
    let mut opening = Opening::default();
    let mut demo = false;
    let mut worker = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--len-checks" => opening.len_checks = true,
            "--drawer" => opening.key = Spot::Drawer,
            "--demo" if !worker => demo = true,
            "--worker" if !demo => worker = true,
            "--help" => {
                println!("{HELP}\nHost options: --demo, --len-checks, --drawer");
                return Ok(());
            }
            _ => return Err(io::Error::other("Unknown option. Try --help.")),
        }
    }
    let mut game = Session::new(opening);
    if worker {
        return worker::run(&mut game, io::stdin().lock(), io::stdout().lock());
    }
    let interactive = io::stdin().is_terminal() && !demo;
    if interactive {
        println!("{HELP}\n\n{}", render(&game.view(Seat::Margaret)));
    }
    let source: Box<dyn BufRead> = if demo {
        let script = include_str!("../examples/no-tea.txt");
        let script = if opening.key == Spot::Drawer {
            script.replace("m tin\n", "m tin\nm drawer\n")
        } else {
            script.into()
        };
        Box::new(io::Cursor::new(script))
    } else {
        Box::new(io::stdin().lock())
    };
    let mut lines = source.lines();
    loop {
        if interactive {
            print!("\n> ");
            io::stdout().flush()?;
        }
        let Some(line) = lines.next().transpose()? else {
            break;
        };
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if input == "quit" {
            break;
        }
        if demo {
            println!("\n> {input}");
        }
        match dispatch(&mut game, input, false) {
            Ok((receipt, view)) => {
                match receipt {
                    Some(Receipt::Applied) => println!("OK"),
                    Some(Receipt::AlreadyApplied) => println!("Already applied"),
                    None => (),
                }
                println!("{}", render(&view));
            }
            Err(e) if interactive => println!("{e}"),
            Err(e) => return Err(io::Error::other(e)),
        }
        if !interactive {
            println!(".");
        }
    }
    Ok(())
}
