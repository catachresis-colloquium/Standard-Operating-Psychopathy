use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
struct Profile(PathBuf);
impl Profile {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "sop-resume-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn file(&self) -> PathBuf {
        self.0.join("st-gabriels-parish/scout.save")
    }
    fn run(&self, commands: &str) -> Output {
        run(&self.0, commands)
    }
}
impl Drop for Profile {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn run(root: &Path, commands: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sop-parish"))
        .arg("--field-replay")
        .env("XDG_STATE_HOME", root)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(commands.as_bytes());
    child.wait_with_output().unwrap()
}
#[test]
fn new_process_resumes_exact_survey_and_ordered_ink() {
    let p = Profile::new();
    assert!(
        p.run("gate\ngate\nwalk 1 0\nmark 10 15 20 20\nmark 20 20 22 16\nquit\n")
            .status
            .success()
    );
    let before = fs::read_to_string(p.file()).unwrap();
    assert!(before.contains("\nparish 1 0\n10\n"));
    assert!(before.ends_with("10 15 20 20\n20 20 22 16\nEND\n"));
    assert!(p.run("quit\n").status.success());
    assert_eq!(fs::read_to_string(p.file()).unwrap(), before);
    assert!(p.run("walk 0 0\ngate\nquit\n").status.success());
    assert_eq!(
        fs::read_to_string(p.file()).unwrap(),
        before.replace("parish 1 0", "door 0 0")
    );
    assert!(p.run("bench\nquit\n").status.success());
    assert_eq!(
        fs::read_to_string(p.file()).unwrap(),
        before.replace("parish 1 0", "dayroom 0 0")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(p.file()).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
#[test]
fn rejects_partial_unknown_or_invalid_saves_and_leaves_them_intact() {
    let p = Profile::new();
    assert!(p.run("quit\n").status.success());
    let good = fs::read_to_string(p.file()).unwrap();
    for bad in [
        good.replace("SCOUT/1", "SCOUT/9"),
        good.replace("END\n", ""),
        good.replace("dayroom 0 0", "dayroom 1 0"),
        good.replace("dayroom 0 0", "parish 200 0"),
        good.replace("0\nSOP-INK", "1\nSOP-INK"),
        "x".repeat(65537),
    ] {
        fs::write(p.file(), &bad).unwrap();
        assert!(!p.run("quit\n").status.success());
        assert_eq!(fs::read_to_string(p.file()).unwrap(), bad);
    }
}
#[test]
fn a_second_writer_cannot_replace_an_active_profile() {
    let p = Profile::new();
    assert!(p.run("quit\n").status.success());
    let before = fs::read(p.file()).unwrap();
    let lock = fs::OpenOptions::new()
        .write(true)
        .open(p.file().with_file_name("scout.lock"))
        .unwrap();
    lock.try_lock().unwrap();
    assert!(!p.run("gate\nquit\n").status.success());
    assert_eq!(fs::read(p.file()).unwrap(), before);
}

#[test]
fn quitting_at_sams_and_during_a_fire_matches_uninterrupted_play() {
    fn play(p: &Profile, script: &str) -> String {
        let mut child = Command::new(env!("CARGO_BIN_EXE_sop-parish"))
            .arg("--shift-replay")
            .env("XDG_STATE_HOME", &p.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(script.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        String::from_utf8(out.stdout).unwrap()
    }
    let p = Profile::new();
    let continuous = Profile::new();
    let file = |p: &Profile| p.0.join("st-gabriels-parish/first-shift.save");
    play(&p, "quit\n");
    play(&continuous, "quit\n");
    // Force the optional incident for this test only. Both profiles start with the same roll.
    let seed = fs::read_to_string(file(&p)).unwrap();
    let (_, survey) = seed.split_once('\n').unwrap();
    let seed = format!("SOP-SHIFT/1 0 0 0 0 0 0 0 0 1 0 0\n{survey}");
    let start = "cups\ngate\ngate\nwalk 1 0\nmark 10 8 14 2\ncollect\n";
    let linger = "wait\n".repeat(6);
    let home = "walk 0 0\ngate\ndennis\nmargaret\nfinish\npage\nquit\n";
    for root in [&p, &continuous] {
        fs::write(file(root), &seed).unwrap();
    }
    play(&continuous, &format!("{start}{linger}{home}"));
    play(&p, &format!("{start}quit\n"));
    let saved = fs::read(file(&p)).unwrap();
    let page = play(&p, "page\nquit\n");
    assert!(page.contains("08:40 Parish (1, 0)"));
    assert!(page.contains("Tea collected at Sam's"));
    assert!(!page.contains("Dennis:"));
    assert_eq!(saved, fs::read(file(&p)).unwrap());
    let page = play(&p, &format!("{linger}page\nquit\n"));
    assert!(page.contains("One wing is burning"));
    let page = play(&p, home);
    assert!(page.contains("hospital is lost"));
    assert!(page.contains("Shift handed over"));
    assert!(page.contains("rang the bell"));
    assert!(page.contains("still waiting"));
    assert_eq!(
        fs::read(file(&p)).unwrap(),
        fs::read(file(&continuous)).unwrap()
    );
    assert!(!p.file().exists());
}
