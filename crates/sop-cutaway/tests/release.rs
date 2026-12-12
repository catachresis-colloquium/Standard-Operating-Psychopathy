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
