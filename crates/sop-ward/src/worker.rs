//! Private stdin/stdout port for the OTP session, not a client protocol.
//! A packet is a big-endian u16 length followed by that many bytes. The
//! caller supplies a trusted seat and must number all state changes.
use crate::{dispatch, render};
use sop_ward::{Receipt, Session};
use std::io::{self, BufRead, Write};

fn reply(game: &mut Session, bytes: &[u8]) -> String {
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b' ')
    {
        return "X".into();
    }
    let line = std::str::from_utf8(bytes).expect("ASCII packet");
    match dispatch(game, line, true) {
        Err(_) => "X".into(),
        Ok((receipt, view)) => {
            let status = match receipt {
                None => 'V',
                Some(Receipt::Applied) => 'A',
                Some(Receipt::AlreadyApplied) => 'R',
            };
            format!("{status}{}", render(&view))
        }
    }
}

pub fn run(game: &mut Session, mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut buf = [0; 64];
    while !input.fill_buf()?.is_empty() {
        let mut size = [0; 2];
        input.read_exact(&mut size)?;
        let packet = buf
            .get_mut(..usize::from(u16::from_be_bytes(size)))
            .ok_or_else(|| io::Error::other("overlong command"))?;
        input.read_exact(packet)?;
        let result = reply(game, packet);
        let len = u16::try_from(result.len()).map_err(io::Error::other)?;
        output.write_all(&len.to_be_bytes())?;
        output.write_all(result.as_bytes())?;
        output.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_or_unnumbered_writes_never_reach_the_journal() {
        let mut game = Session::new(Default::default());
        for packet in ["m walk", "m 1 walk\nd", "m 1 walk d", "m 2 walk", "m 1 𝟙"] {
            assert_eq!(reply(&mut game, packet.as_bytes()), "X");
        }
        for input in [&[0, 65][..], &[0, 4, b'm'], &[0]] {
            assert!(run(&mut game, input, io::sink()).is_err());
        }
        assert!(game.journal().is_empty());
    }
}
