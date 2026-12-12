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
