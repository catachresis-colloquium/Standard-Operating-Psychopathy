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

/// One ready vote must not move the clock -- and, therefore, must not change
/// the other seat's page.
///
/// This is the mutant `verification/creusot/check.sh` builds and the prover
/// refuses: `margaret && dennis` rewritten to `margaret || dennis`. Creusot
/// shows `vc_advance` false, which is solver evidence about `kernel::advance`.
/// This test is the shell control that proves the same fault is visible in the
/// bytes a seat receives, not only in a goal. Before it existed, a one-vote
/// advance would have passed `leak-control`, which mutates only the cursor.
#[test]
fn one_ready_vote_does_not_move_the_clock_or_the_other_seat() {
    // Dennis readies, then asks for his page again. The clock must not move.
    let alone = run(&[], "d ready\nd\n");
    assert!(
        alone.contains("Morning · Dennis"),
        "one vote moved the clock:\n{alone}"
    );
    assert!(!alone.contains("Afternoon"), "one vote advanced the phase");

    // Margaret readies too. Now the clock moves, visibly, for Dennis.
    let both = run(&[], "d ready\nm ready\nd\n");
    assert!(
        both.contains("Afternoon · Dennis"),
        "two votes left the clock where it was:\n{both}"
    );
}
