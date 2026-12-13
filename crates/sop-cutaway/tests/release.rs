use sop_cutaway::{
    Memory, Room, Scene,
    display::{self, Canvas, Controls, Intent, WIDTH},
};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn host(args: &[&str], inputs: &[u8]) -> Vec<String> {
    let binary = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/sop-ward");
    let mut child = Command::new(binary)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("build sop-ward first");
    child.stdin.take().unwrap().write_all(inputs).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn pixels(frame: &str) -> Vec<u32> {
    let mut app = display::cutaway(Scene::decode(frame).unwrap());
    app.update();
    app.world().resource::<Canvas>().0.clone()
}

#[test]
fn a_search_changes_offers_and_memory_over_fixed_kitchen_geometry() {
    let pages = host(&["--cutaway"], b"wst");
    assert_eq!(pages.len(), 4);
    let scenes: Vec<_> = pages.iter().map(|s| Scene::decode(s).unwrap()).collect();
    assert_eq!(scenes[0].room, Room::Dayroom);
    assert_eq!(scenes[1].room, Room::Kitchen);
    assert_eq!(scenes[1].memory, Memory::Unsearched);
    assert!(!scenes[1].take);
    assert_eq!(scenes[2].memory, Memory::Found);
    assert!(scenes[2].take);
    assert_eq!(scenes[3].memory, Memory::Pocket);
    let shots: Vec<_> = pages.iter().map(|p| pixels(p)).collect();
    let room = 60 * WIDTH..178 * WIDTH;
    assert_ne!(shots[0][room.clone()], shots[1][room.clone()]);
    assert_eq!(shots[1][room.clone()], shots[2][room.clone()]);
    assert_eq!(shots[2][room.clone()], shots[3][room]);
    assert_ne!(shots[1], shots[2]);
    assert_ne!(shots[2], shots[3]);
    for (index, allowed) in [(1, false), (2, true), (3, false)] {
        let mut app = display::cutaway(Scene::decode(&pages[index]).unwrap());
        app.world_mut().resource_mut::<Controls>().pressed = Some(Intent::Take);
        app.update();
        assert_eq!(app.world().resource::<Controls>().send.is_some(), allowed);
    }

    // Both residents occupy the kitchen. Only Dennis searches. Margaret never
    // gets an extra release, a search memory, or the newly available action.
    let both = b"m walk\nd walk\nd tin\n";
    let m = host(&["--frames", "m"], both);
    let d = host(&["--frames", "d"], both);
    assert_eq!((m.len(), d.len()), (2, 3));
    assert_eq!(Scene::decode(d.last().unwrap()).unwrap(), scenes[2]);
    let other: serde_json::Value = serde_json::from_str(m.last().unwrap()).unwrap();
    assert_eq!(other["view"]["cognition"]["room"], "kitchen");
    assert!(other["view"]["cognition"]["last_search"].is_null());
    assert!(
        !other["view"]["actions"]
            .as_array()
            .unwrap()
            .contains(&"take".into())
    );
    assert!(Scene::decode(m.last().unwrap()).is_err());
}

#[test]
fn private_take_is_silent_until_dennis_searches() {
    let a = host(&["--frames", "d"], b"d walk\nm walk\nm tin\nd tin\n");
    let b = host(
        &["--frames", "d"],
        b"d walk\nm walk\nm tin\nm take\nd tin\n",
    );
    assert_eq!((a.len(), b.len()), (3, 3));
    for i in 0..2 {
        assert_eq!(a[i], b[i]);
        assert_eq!(pixels(&a[i]), pixels(&b[i]));
    }
    assert_eq!(Scene::decode(&a[2]).unwrap().memory, Memory::Found);
    assert_eq!(Scene::decode(&b[2]).unwrap().memory, Memory::Empty);
    assert_ne!(pixels(&a[2]), pixels(&b[2]));
}

#[test]
fn hidden_openings_match_through_entry_and_diverge_only_on_own_probe() {
    let tin = host(&["--frames", "d"], b"d walk\nd tin\n");
    let drawer = host(&["--drawer", "--frames", "d"], b"d walk\nd tin\n");
    assert_eq!((tin.len(), drawer.len()), (3, 3));
    assert_eq!(&tin[..2], &drawer[..2]);
    for i in 0..2 {
        assert_eq!(pixels(&tin[i]), pixels(&drawer[i]));
    }
    assert_ne!(pixels(&tin[2]), pixels(&drawer[2]));
}

#[test]
fn posting_out_of_sight_only_changes_the_canvas_on_return_to_the_dayroom() {
    let bare = host(
        &["--frames", "d"],
        b"d walk\nm walk\nm tin\nm walk\nd walk\n",
    );
    let pinned = host(
        &["--frames", "d"],
        b"d walk\nm walk\nm tin\nm walk\nm pin\nd walk\n",
    );
    assert_eq!((bare.len(), pinned.len()), (3, 3));
    assert_eq!(&bare[..2], &pinned[..2]);
    assert_eq!(Scene::decode(&pinned[1]).unwrap().board, None);
    assert_eq!(pixels(&bare[1]), pixels(&pinned[1]));
    assert_eq!(Scene::decode(&bare[2]).unwrap().board, Some(false));
    assert_eq!(Scene::decode(&pinned[2]).unwrap().board, Some(true));
    assert_ne!(pixels(&bare[2]), pixels(&pinned[2]));
}

#[test]
fn one_dayroom_door_returns_to_the_same_live_seat_and_blocks_remote_actions_outside() {
    use sop_cutaway::display::Page;
    use sop_cutaway::site::{Cell, Projection, Site, SiteKey, THRESHOLD};
    use std::io::{BufRead, BufReader};

    let binary = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/sop-ward");
    let mut child = Command::new(binary)
        .arg("--cutaway")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut worker_in = child.stdin.take().unwrap();
    let worker_out = BufReader::new(child.stdout.take().unwrap());
    let mut pages = worker_out
        .lines()
        .map(|line| Scene::decode(&line.unwrap()).unwrap());
    let mut app = display::cutaway(pages.next().unwrap());
    app.update();

    // Drive the native controller and deliver exactly its accepted ward commands.
    for intent in [Intent::Walk, Intent::Search, Intent::Take, Intent::Walk] {
        app.world_mut().resource_mut::<Controls>().pressed = Some(intent);
        app.update();
        let sent = app.world().resource::<Controls>().send.unwrap();
        assert_eq!(sent, intent);
        worker_in.write_all(&[sent.byte()]).unwrap();
        worker_in.flush().unwrap();
        app.world_mut().resource_mut::<Page>().0 = pages.next().unwrap();
        app.update();
        if app.world().resource::<Page>().0.room == Room::Kitchen {
            app.world_mut().resource_mut::<Controls>().site_key = Some(SiteKey::Door);
            app.update();
            assert!(
                !app.world().resource::<Site>().outside(),
                "pantry is not the entrance"
            );
        }
    }
    assert_eq!(app.world().resource::<Page>().0.memory, Memory::Pocket);
    let dayroom = app.world().resource::<Canvas>().0.clone();
    macro_rules! press {
        ($key:expr) => {{
            app.world_mut().resource_mut::<Controls>().site_key = Some($key);
            app.update();
            assert_eq!(app.world().resource::<Controls>().send, None);
        }};
    }
    press!(SiteKey::Door);
    assert!(app.world().resource::<Site>().outside());
    assert_eq!(app.world().resource::<Site>().cell, THRESHOLD);
    let plan = app.world().resource::<Canvas>().0.clone();
    assert_ne!(plan, dayroom);
    assert_eq!(Projection::Plan.centre(THRESHOLD), (229, 134));
    assert_eq!(plan[134 * WIDTH + 229], 0x354e68);
    press!(SiteKey::North);
    assert_eq!(
        app.world().resource::<Site>().cell,
        THRESHOLD,
        "building wall"
    );
    press!(SiteKey::East);
    press!(SiteKey::Door);
    assert!(app.world().resource::<Site>().outside());
    assert_eq!(app.world().resource::<Site>().cell, Cell(9, 6));
    for intent in [Intent::Walk, Intent::Search, Intent::Take] {
        app.world_mut().resource_mut::<Controls>().pressed = Some(intent);
        app.update();
        assert_eq!(app.world().resource::<Controls>().send, None);
    }
    press!(SiteKey::Project);
    assert_eq!(app.world().resource::<Site>().cell, Cell(9, 6));
    press!(SiteKey::West);
    assert_eq!(app.world().resource::<Site>().cell, THRESHOLD);
    assert_eq!(Projection::Isometric.centre(THRESHOLD), (215, 121));
    let iso = &app.world().resource::<Canvas>().0;
    assert_eq!(iso[121 * WIDTH + 215], 0x354e68);
    assert_ne!(iso, &plan);
    press!(SiteKey::Door);
    assert!(!app.world().resource::<Site>().outside());
    assert_eq!(app.world().resource::<Canvas>().0, dayroom);
    assert_eq!(app.world().resource::<Page>().0.memory, Memory::Pocket);
    // A subsequent action succeeds on the same pipe, seat and worker.
    worker_in.write_all(b"w").unwrap();
    worker_in.flush().unwrap();
    let next = pages.next().unwrap();
    assert_eq!((next.room, next.memory), (Room::Kitchen, Memory::Pocket));
    drop(worker_in);
    assert!(pages.next().is_none());
    assert!(child.wait().unwrap().success());
}

#[test]
fn hidden_openings_match_in_both_grounds_projections_and_on_return() {
    use sop_cutaway::site::SiteKey;
    let visit = |frame: &str| {
        let mut app = display::cutaway(Scene::decode(frame).unwrap());
        let mut images = Vec::new();
        for key in [
            None,
            Some(SiteKey::Door),
            Some(SiteKey::Project),
            Some(SiteKey::Door),
        ] {
            app.world_mut().resource_mut::<Controls>().site_key = key;
            app.update();
            images.push(app.world().resource::<Canvas>().0.clone());
        }
        assert_eq!(images[0], images[3]);
        assert_ne!(images[0], images[1]);
        assert_ne!(images[1], images[2]);
        images
    };
    let tin = host(&["--frames", "d"], b"");
    let drawer = host(&["--drawer", "--frames", "d"], b"");
    assert_eq!((tin.len(), drawer.len()), (1, 1));
    assert_eq!(visit(&tin[0]), visit(&drawer[0]));
}
