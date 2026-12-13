//! Opt-in single-seat, same-machine prototype. Not a public HTTP server.
use std::{
    fmt::Write as _,
    fs::File,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    time::Duration,
};

use sop_ward::{Action, Receipt, Request, Seat, Session, Spot};

const SEAT: Seat = Seat::Dennis;
const HTML: &str = include_str!("kitchen.html");
const JS: &str = include_str!("kitchen.js");
const MAX_HEADERS: u64 = 8192;

fn request(game: &mut Session, seat: Seat, action: Action) -> Option<Receipt> {
    game.submit(Request {
        seat,
        number: game.view(seat).next,
        action,
    })
    .ok()
}

fn player_frame(game: &mut Session, action: Option<Action>) -> String {
    let response = action.map(|action| match request(game, SEAT, action) {
        Some(Receipt::Applied) => "applied",
        Some(Receipt::AlreadyApplied) => "already_applied",
        None => "rejected",
    });
    super::frame_json(&game.view(SEAT), response)
}

fn token() -> io::Result<String> {
    let mut bytes = [0; 24];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    let mut code = String::with_capacity(48);
    for byte in bytes {
        write!(&mut code, "{byte:02x}").expect("writing to a string");
    }
    Ok(code)
}

/// Hand the private link to the operator without putting the bearer secret
/// in stdout, where shells, supervisors and CI commonly capture logs.
/// A launcher may supply an inherited descriptor; direct runs use the tty.
fn hand_off_private_link(origin: &str, secret: &str, launch_fd: Option<i32>) -> io::Result<()> {
    let line = format!("Open this private local URL: {origin}/#{secret}\n");
    if let Some(fd) = launch_fd {
        #[cfg(unix)]
        {
            use std::os::unix::io::FromRawFd;
            // SAFETY: the launcher contract passes a writable descriptor it
            // opened for this one line. ManuallyDrop leaves ownership there.
            let mut pipe = std::mem::ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
            pipe.write_all(line.as_bytes())?;
            return pipe.flush();
        }
        #[cfg(not(unix))]
        {
            let _ = fd;
            return Err(io::Error::other("launch descriptor is Unix-only"));
        }
    }
    let mut tty = std::fs::OpenOptions::new().write(true).open("/dev/tty")?;
    tty.write_all(line.as_bytes())?;
    tty.flush()
}

pub fn run(mut game: Session, launch_fd: Option<i32>) -> io::Result<()> {
    let secret = token()?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let host = listener.local_addr()?.to_string();
    if request(&mut game, SEAT, Action::Walk) != Some(Receipt::Applied) {
        return Err(io::Error::other("could not place Dennis in the kitchen"));
    }
    let auth = format!("Bearer {secret}");
    let origin = format!("http://{host}");
    hand_off_private_link(&origin, &secret, launch_fd)?;
    println!("Live kitchen ready on loopback. Private link handed off separately.");
    io::stdout().flush()?;
    for connection in listener.incoming() {
        let Ok(mut stream) = connection else { continue };
        // A stalled local request must not block the player indefinitely.
        let timeout = Some(Duration::from_secs(2));
        if stream.set_read_timeout(timeout).is_ok() && stream.set_write_timeout(timeout).is_ok() {
            let _ = serve(&mut stream, &mut game, &host, &origin, &auth);
        }
    }
    Ok(())
}

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\nReferrer-Policy: same-origin\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Content-Security-Policy: default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'\r\n\r\n{body}",
        body.len()
    )
}

fn serve(
    stream: &mut TcpStream,
    game: &mut Session,
    host: &str,
    origin: &str,
    auth: &str,
) -> io::Result<()> {
    const TEXT: &str = "text/plain; charset=utf-8";
    let mut input = BufReader::new(&mut *stream).take(MAX_HEADERS);
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Ok(());
    }
    let Some(head) = line.strip_suffix(" HTTP/1.1\r\n") else {
        return respond(stream, "400 Bad Request", TEXT, "Bad request.");
    };
    let head = head.to_owned();
    let mut got_host = false;
    let mut got_origin = false;
    let mut authenticated = false;
    let mut length = false;
    loop {
        line.clear();
        input.read_line(&mut line)?;
        if line == "\r\n" {
            break;
        }
        let Some((name, value)) = line.strip_suffix("\r\n").and_then(|s| s.split_once(':')) else {
            return respond(stream, "400 Bad Request", TEXT, "Bad headers.");
        };
        let value = value.trim();
        if name.eq_ignore_ascii_case("host") {
            if got_host || value != host {
                return respond(stream, "403 Forbidden", TEXT, "Local host only.");
            }
            got_host = true;
        } else if name.eq_ignore_ascii_case("origin") {
            if got_origin || value != origin {
                return respond(stream, "403 Forbidden", TEXT, "Local origin only.");
            }
            got_origin = true;
        } else if name.eq_ignore_ascii_case("authorization") {
            if authenticated || value != auth {
                return respond(
                    stream,
                    "403 Forbidden",
                    TEXT,
                    "Private player link required.",
                );
            }
            authenticated = true;
        } else if name.eq_ignore_ascii_case("content-length") {
            if length || value != "0" {
                return respond(stream, "400 Bad Request", TEXT, "No request body.");
            }
            length = true;
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            return respond(stream, "400 Bad Request", TEXT, "No request body.");
        }
    }
    if !got_host {
        return respond(stream, "403 Forbidden", TEXT, "Local host only.");
    }
    match head.as_str() {
        "GET /" => return respond(stream, "200 OK", "text/html; charset=utf-8", HTML),
        "GET /kitchen.js" => {
            return respond(stream, "200 OK", "text/javascript; charset=utf-8", JS);
        }
        _ => (),
    }
    let action = match head.as_str() {
        "GET /state" => None,
        "POST /search" => Some(Action::Look(Spot::Tin)),
        "POST /take" => Some(Action::Take),
        "POST /unlock" => Some(Action::Unlock),
        _ => return respond(stream, "404 Not Found", TEXT, "Not found."),
    };
    if !authenticated {
        return respond(
            stream,
            "403 Forbidden",
            TEXT,
            "Private player link required.",
        );
    }
    respond(
        stream,
        "200 OK",
        "application/json",
        &player_frame(game, action),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sop_ward::Opening;

    fn staged() -> Session {
        let mut game = Session::new(Opening::default());
        assert_eq!(
            request(&mut game, SEAT, Action::Walk),
            Some(Receipt::Applied)
        );
        assert_eq!(
            request(&mut game, Seat::Margaret, Action::Walk),
            Some(Receipt::Applied)
        );
        assert_eq!(
            request(&mut game, Seat::Margaret, Action::Look(Spot::Tin)),
            Some(Receipt::Applied)
        );
        game
    }

    #[test]
    fn private_key_move_changes_no_player_frame_before_search() {
        let mut a = staged();
        let mut b = staged();
        let before = player_frame(&mut b, None);
        assert_eq!(
            request(&mut b, Seat::Margaret, Action::Take),
            Some(Receipt::Applied)
        );
        assert_eq!(before, player_frame(&mut b, None));
        assert_eq!(player_frame(&mut a, None), player_frame(&mut b, None));
        assert!(
            player_frame(&mut a, Some(Action::Look(Spot::Tin))).contains("\"result\":\"found\"")
        );
        assert!(
            player_frame(&mut b, Some(Action::Look(Spot::Tin))).contains("\"result\":\"empty\"")
        );
    }

    #[test]
    fn an_own_unlock_changes_the_public_door_after_taking_the_key() {
        let mut game = staged();
        assert!(player_frame(&mut game, None).contains("\"open\":false"));
        assert!(
            player_frame(&mut game, Some(Action::Unlock)).contains("\"response\":\"rejected\"")
        );
        player_frame(&mut game, Some(Action::Look(Spot::Tin)));
        player_frame(&mut game, Some(Action::Take));
        let unlocked = player_frame(&mut game, Some(Action::Unlock));
        assert!(unlocked.contains("\"response\":\"applied\""));
        assert!(unlocked.contains("\"open\":true"));
    }
}
