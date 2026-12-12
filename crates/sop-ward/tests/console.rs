use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], script: &str) -> String {
    let mut process = Command::new(env!("CARGO_BIN_EXE_sop-ward"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn paired_runs_match_byte_for_byte_through_the_last_sealed_frame() {
    let script = "m walk\nm tin\nm walk\nm pin\nd read\nd listen\nm walk\nm take\nd\n";
    let copied = run(&[], script);
    let checked = run(&["--len-checks"], script);
    assert_eq!(copied, checked);
    assert!(copied.contains("Jean: “The key was behind the biscuit tin.”  Len:"));
    let frames: Vec<_> = copied.split("\n.\n").collect();
    // Dennis sees no change across Margaret's unobserved walk and take.
    assert_eq!(frames[5].strip_prefix("OK\n"), Some(frames[8]));
    let ask = format!("{script}d ask\n");
    assert!(run(&[], &ask).contains("I read it on the board"));
    assert!(run(&["--len-checks"], &ask).contains("I looked myself"));
}

#[test]
fn scripts_resume_after_a_retry_and_the_example_plays_both_openings() {
    let log = run(&[], "m 1 walk\nm 1 walk\nm 2 tin\n");
    assert!(log.contains("Already applied"));
    assert!(log.contains("Your last search: The key was behind the biscuit tin"));
    let plain = run(&["--demo"], "");
    assert_eq!(plain, run(&["--demo"], ""));
    assert!(plain.contains("Afternoon · Dennis"));
    let drawer = run(&["--demo", "--len-checks", "--drawer"], "");
    assert!(drawer.contains("No key behind the biscuit tin"));
    assert!(drawer.contains("tea served"));
}

fn frame_run(args: &[&str], script: &str) -> Vec<String> {
    run(args, script).lines().map(str::to_owned).collect()
}

fn frame_contract(frames: &[String]) -> Result<(), &'static str> {
    if frames.len() != 7 {
        return Err("expected seven authorised releases");
    }
    if frames.iter().any(|frame| {
        !frame.starts_with("{\"schema\":\"sop-seat-frame/1\"") || !frame.ends_with('}')
    }) {
        return Err("not a sop-seat-frame/1 JSON record");
    }
    if frames[0].contains("\"response\":null")
        && frames[1].contains("\"response\":null")
        && frames[2..]
            .iter()
            .all(|frame| frame.contains("\"response\":\"applied\""))
    {
        Ok(())
    } else {
        Err("response does not match the requesting seat")
    }
}

#[test]
fn one_seat_frames_release_only_that_seats_page_and_responses() {
    let prefix = "m walk\nm tin\nm walk\nm pin\nd read\nd listen\nm walk\n";
    let mut histories = Vec::new();
    for checked in [false, true] {
        for taken in [false, true] {
            let mut script = prefix.to_owned();
            if taken {
                script.push_str("m take\n");
            }
            // This is a trusted operator query, not an extra resident release.
            script.push_str("d\nd ask\nd walk\nd tin\n");
            let args = if checked {
                vec!["--frames", "d", "--len-checks"]
            } else {
                vec!["--frames", "d"]
            };
            let frames = frame_run(&args, &script);
            assert_eq!(frame_contract(&frames), Ok(()));
            assert!(
                frames
                    .iter()
                    .all(|frame| frame.contains("\"seat\":\"dennis\""))
            );
            assert!(frames.iter().all(|frame| !frame.contains("sighting_count")));
            histories.push(frames);
        }
    }

    // The seven-action and eight-action host histories produce exactly the
    // same resident stream before the question. Private move/take count is
    // not exposed as an identical extra frame.
    for history in &histories[1..] {
        assert_eq!(&histories[0][..4], &history[..4]);
    }

    // Same page before Len's answer; then the four permitted continuations
    // distinguish exactly 1, 2, 2 and 4 of the paired histories.
    for (index, expected) in [(0, 1), (4, 2), (5, 2), (6, 4)] {
        let distinct = histories
            .iter()
            .map(|history| &history[index])
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        assert_eq!(distinct, expected, "release {index}");
    }

    // A deliberately duplicated frame is caught by the release-count gate.
    let mut mutant = histories[0].clone();
    mutant.insert(2, mutant[1].clone());
    assert_eq!(
        frame_contract(&mutant),
        Err("expected seven authorised releases")
    );
}

#[test]
fn checked_in_resident_recording_is_generated_by_the_rust_rules() {
    let script = include_str!("../examples/dennis-recording.txt");
    let expected = include_str!("../examples/dennis-recording.frames.jsonl");
    assert_eq!(run(&["--frames", "d"], script), expected);
    assert!(expected.contains("\"result\":\"empty\",\"spot\":\"tin\""));
    assert!(expected.contains("\"open\":true"));
    assert!(expected.contains("\"tea\":true"));
}

#[test]
fn a_public_unlock_releases_a_new_page_but_hidden_searches_do_not() {
    let frames = frame_run(&["--frames", "d"], "m walk\nm tin\nm take\nm unlock\n");
    assert_eq!(frames.len(), 2);
    assert!(frames[0].contains("\"open\":false"));
    assert!(frames[1].contains("\"open\":true"));
    assert!(
        frames
            .iter()
            .all(|frame| frame.contains("\"seat\":\"dennis\""))
    );
}

#[test]
fn frame_retries_reply_once_without_exposing_the_host_journal() {
    let frames = frame_run(&["--frames", "m"], "m 1 walk\nm 1 walk\nd 1 walk\n");
    assert_eq!(frames.len(), 3); // initial, applied, retry reply; D's move is private to D
    assert!(frames[1].contains("\"response\":\"applied\""));
    assert!(frames[2].contains("\"response\":\"already_applied\""));
    assert!(
        frames
            .iter()
            .all(|frame| !frame.contains("journal") && !frame.contains("tick"))
    );
}
