//! Private stdin/stdout port for the OTP session, not a client protocol.
//! A packet is a big-endian u16 length followed by that many bytes. The
//! caller supplies a trusted seat and must number all state changes.
use crate::{dispatch, render};
use sop_ward::{Receipt, Session};
use std::io::{self, BufRead, Write};

fn reply(game: &mut Session, bytes: &[u8]) -> String {
    let Ok(line) = std::str::from_utf8(bytes) else {
        return "X".into();
    };
    // Keep the local console permissive. The port accepts only v1 encodings.
    let mut fields = line.split(' ');
    if !matches!(fields.next(), Some("m" | "d")) {
        return "X".into();
    }
    if let Some(number) = fields.next() {
        let Some(word) = fields.next() else {
            return "X".into();
        };
        if fields.next().is_some()
            || !matches!(number.as_bytes().first(), Some(b'1'..=b'9'))
            || number.parse::<u32>().is_err()
            || !(1..=16).contains(&word.len())
            || !word.bytes().all(|b| b.is_ascii_lowercase())
        {
            return "X".into();
        }
    }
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
        for packet in [
            " m",
            "m ",
            "m  1 walk",
            "m 01 walk",
            "m +1 walk",
            "m 1 walk ",
            "m walk",
            "m 1 walk\nd",
            "m 1 walk d",
            "m 2 walk",
            "m 1 𝟙",
        ] {
            assert_eq!(reply(&mut game, packet.as_bytes()), "X");
        }
        for input in [&[0, 65][..], &[0, 4, b'm'], &[0]] {
            assert!(run(&mut game, input, io::sink()).is_err());
        }
        assert!(game.journal().is_empty());
    }

    #[test]
    fn idris_v1_trace_matches_framed_worker() {
        let mut game = Session::new(Default::default());
        let trace = include_str!("../../../verification/session/v1.tsv");
        assert!(!trace.is_empty());
        for row in trace.lines() {
            let (expected, packet) = row.split_once('\t').unwrap();
            let before = Session::replay(Default::default(), game.journal()).unwrap();
            let mut input = (packet.len() as u16).to_be_bytes().to_vec();
            input.extend_from_slice(packet.as_bytes());
            let mut out = Vec::new();
            run(&mut game, input.as_slice(), &mut out).unwrap();
            assert_eq!(
                usize::from(u16::from_be_bytes([out[0], out[1]])),
                out.len() - 2
            );
            assert_eq!(&out[2..3], expected.as_bytes(), "{row}");
            if expected != "A" {
                assert!(game == before, "{row}");
            } else {
                assert_eq!(game.journal().len(), before.journal().len() + 1);
            }
            if expected == "X" {
                assert_eq!(out.len(), 3);
            } else {
                let seat = match packet.as_bytes()[0] {
                    b'm' => crate::Seat::Margaret,
                    b'd' => crate::Seat::Dennis,
                    _ => panic!("unknown seat"),
                };
                assert_eq!(&out[3..], render(&game.view(seat)).as_bytes());
            }
        }
    }
}
