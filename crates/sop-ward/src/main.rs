//! Trusted local console. An operator can select either resident. This is
//! not a network listener, an authentication mechanism or a release client.
mod kitchen;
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
Type quit to leave.

Fixture export: --frames m|d emits one seat’s initial view and permitted
updates as sop-seat-frame/1 JSON lines. Operator-only seat queries do not emit.";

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

fn seat_name(seat: Seat) -> &'static str {
    match seat {
        Seat::Margaret => "margaret",
        Seat::Dennis => "dennis",
    }
}

fn room_name(room: Room) -> &'static str {
    match room {
        Room::Dayroom => "dayroom",
        Room::Kitchen => "kitchen",
    }
}

fn spot_name(spot: Spot) -> &'static str {
    match spot {
        Spot::Tin => "tin",
        Spot::Drawer => "drawer",
    }
}

fn finding_json(finding: Finding) -> String {
    match finding {
        Finding::Found(spot) => {
            format!("{{\"result\":\"found\",\"spot\":\"{}\"}}", spot_name(spot))
        }
        Finding::Empty(spot) => {
            format!("{{\"result\":\"empty\",\"spot\":\"{}\"}}", spot_name(spot))
        }
    }
}

fn option_finding_json(finding: Option<Finding>) -> String {
    finding.map_or_else(|| "null".into(), finding_json)
}

fn action_json(action: Action) -> String {
    match action {
        Action::Walk => "\"walk\"".into(),
        Action::Look(spot) => format!("{{\"look\":\"{}\"}}", spot_name(spot)),
        Action::Take => "\"take\"".into(),
        Action::Pin => "\"pin\"".into(),
        Action::Read => "\"read\"".into(),
        Action::Remove => "\"remove\"".into(),
        Action::Listen => "\"listen\"".into(),
        Action::AskLen => "\"ask_len\"".into(),
        Action::Unlock => "\"unlock\"".into(),
        Action::Cups => "\"cups\"".into(),
        Action::Brew => "\"brew\"".into(),
        Action::Ready => "\"ready\"".into(),
    }
}

/// Stable fixture envelope. It contains only the chosen seat's View and an
/// explicit response to that seat's own request; never a host tick or cause.
fn frame_json(view: &View, response: Option<&str>) -> String {
    let mind = view.cognition;
    let shared = view.shared;
    let actions = view
        .actions
        .iter()
        .copied()
        .map(action_json)
        .collect::<Vec<_>>()
        .join(",");
    let recall = mind
        .recall
        .map_or_else(|| "null".into(), |s| format!("\"{}\"", spot_name(s)));
    let board = mind
        .board_occupied
        .map_or_else(|| "null".into(), |b| b.to_string());
    let len_answer = mind
        .len_answer
        .map_or_else(|| "null".into(), |b| b.to_string());
    let voices = mind.voices.map_or_else(
        || "null".into(),
        |[jean, len]| format!("[{},{}]", finding_json(jean), finding_json(len)),
    );
    let response = response.map_or_else(|| "null".into(), |s| format!("\"{s}\""));
    let affect = match view.affect {
        Affect::Expectant => "expectant",
        Affect::Uneasy => "uneasy",
        Affect::Relieved => "relieved",
    };
    // All field names and strings in this closed schema are ASCII. Emit each
    // object in JCS key order; preserve the order of actions and voices.
    format!(
        concat!(
            r#"{{"response":{response},"schema":"sop-seat-frame/1","view":{{"#,
            r#""actions":[{actions}],"affect":"{affect}","cognition":{{"#,
            r#""board_occupied":{board},"last_read":{read},"last_search":{search},"#,
            r#""len_answer":{answer},"pocket":{pocket},"recall":{recall},"#,
            r#""room":"{room}","voices":{voices}}},"next":{next},"ready":{ready},"#,
            r#""seat":"{seat}","shared":{{"cups":{cups},"open":{open},"#,
            r#""phase":{phase},"tea":{tea}}}}}}}"#,
        ),
        response = response,
        actions = actions,
        affect = affect,
        board = board,
        read = option_finding_json(mind.last_read),
        search = option_finding_json(mind.last_search),
        answer = len_answer,
        pocket = mind.pocket,
        recall = recall,
        room = room_name(mind.room),
        voices = voices,
        next = view.next,
        ready = view.ready,
        seat = seat_name(view.seat),
        cups = shared.cups,
        open = shared.open,
        phase = shared.phase,
        tea = shared.tea,
    )
}

fn emit_frame(view: &View, response: Option<&str>) {
    println!("{}", frame_json(view, response));
}

fn input_seat(line: &str) -> Option<Seat> {
    match line.split_whitespace().next()? {
        "m" => Some(Seat::Margaret),
        "d" => Some(Seat::Dennis),
        _ => None,
    }
}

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

// Local child of the cutaway window. Bind the resident here. The pipe accepts
// only fixed one-byte intentions and has no seat, view or author query.
fn cutaway() -> io::Result<()> {
    use std::io::Read;
    let mut game = Session::new(Opening::default());
    let seat = Seat::Dennis;
    let mut response = None;
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    loop {
        let view = game.view(seat);
        writeln!(output, "{}", frame_json(&view, response))?;
        output.flush()?;
        let mut key = [0u8; 1];
        if input.read(&mut key)? == 0 {
            return Ok(());
        }
        let action = match key[0] {
            b'w' => Action::Walk,
            b's' => Action::Look(Spot::Tin),
            b't' => Action::Take,
            _ => return Err(io::Error::other("Unknown cutaway control")),
        };
        response = Some(
            match game.submit(Request {
                seat,
                number: view.next,
                action,
            }) {
                Ok(Receipt::Applied) => "applied",
                _ => "rejected",
            },
        );
    }
}

fn main() -> io::Result<()> {
    if std::env::args().skip(1).eq(["--cutaway"]) {
        return cutaway();
    }
    let mut opening = Opening::default();
    let mut demo = false;
    let mut worker = false;
    let mut frames = None;
    let mut live_kitchen = false;
    let mut launch_file: Option<std::path::PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--len-checks" => opening.len_checks = true,
            "--drawer" => opening.key = Spot::Drawer,
            "--demo" if !worker && !live_kitchen && frames.is_none() => demo = true,
            "--worker" if !demo && !live_kitchen && frames.is_none() => worker = true,
            "--frames" if !demo && !worker && !live_kitchen && frames.is_none() => {
                frames = Some(match args.next().as_deref() {
                    Some("m") => Seat::Margaret,
                    Some("d") => Seat::Dennis,
                    _ => return Err(io::Error::other("Use --frames m or --frames d.")),
                });
            }
            "--frames" => return Err(io::Error::other("Use --frames exactly once, with m or d.")),
            "--live-kitchen" if !demo && !worker && frames.is_none() && !live_kitchen => {
                live_kitchen = true;
            }
            "--launch-link-file" if live_kitchen && launch_file.is_none() => {
                launch_file = Some(
                    args.next()
                        .filter(|value| !value.is_empty())
                        .map(std::path::PathBuf::from)
                        .ok_or_else(|| {
                            io::Error::other(
                                "Use --launch-link-file with a private FIFO/file path.",
                            )
                        })?,
                );
            }
            "--help" => {
                println!(
                    "{HELP}\nHost options: --demo, --len-checks, --drawer, --frames m|d, --live-kitchen"
                );
                return Ok(());
            }
            _ => return Err(io::Error::other("Unknown option. Try --help.")),
        }
    }
    let mut game = Session::new(opening);
    if live_kitchen {
        return kitchen::run(game, launch_file.as_deref());
    }
    if worker {
        return worker::run(&mut game, io::stdin().lock(), io::stdout().lock());
    }
    let interactive = io::stdin().is_terminal() && !demo && frames.is_none();
    let mut last_frame = frames.map(|seat| game.view(seat));
    if let (Some(_), Some(view)) = (frames, last_frame.as_ref()) {
        emit_frame(view, None);
    }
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
        if let Some(seat) = frames {
            let actor = input_seat(input);
            match dispatch(&mut game, input, false) {
                Ok((Some(receipt), _)) if actor == Some(seat) => {
                    let response = match receipt {
                        Receipt::Applied => "applied",
                        Receipt::AlreadyApplied => "already_applied",
                    };
                    let current = game.view(seat);
                    emit_frame(&current, Some(response));
                    last_frame = Some(current);
                }
                Ok((Some(_), _)) => {
                    let current = game.view(seat);
                    if last_frame.as_ref() != Some(&current) {
                        emit_frame(&current, None);
                        last_frame = Some(current);
                    }
                }
                Ok((None, _)) => (), // host-only seat query, not a player release
                Err(_) if actor == Some(seat) && input.split_whitespace().count() > 1 => {
                    let current = game.view(seat);
                    emit_frame(&current, Some("rejected"));
                    last_frame = Some(current);
                }
                Err(e) => return Err(io::Error::other(e)),
            }
            continue;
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
