use super::*;
use crate::residents::{Crossing, DURATION, Resident};
use crate::{
    Location,
    shift::{Fire, Shift},
};

const FLOOR: i32 = 498;
const DOOR_X: i32 = 560;

struct Pose {
    x: i32,
    y: i32,
    facing: i32,
    stride: i32,
    lift: i32,
    moving: bool,
}

fn station(r: Resident, room: Location) -> i32 {
    match (r, room) {
        (Resident::Dennis, Location::Kitchen) => 892,
        (Resident::Margaret, Location::Kitchen) => 766,
        (Resident::Dennis, _) => 342,
        (Resident::Margaret, _) => 222,
    }
}
fn pose(r: Resident, room: Location, crossing: Option<Crossing>) -> Pose {
    let x = station(r, room);
    let y = if r == Resident::Dennis { 531 } else { 560 };
    let Some(c) = crossing.filter(|c| c.resident == r) else {
        return Pose {
            x,
            y,
            facing: if x < DOOR_X { 1 } else { -1 },
            stride: 0,
            lift: 0,
            moving: false,
        };
    };
    let end = station(r, c.destination());
    let dir = (end - x).signum();
    let t = c.elapsed as f32;
    let phase = ((t - 220.) / (DURATION as f32 - 440.)).clamp(0., 1.);
    let distance = (end - x) as f32 * phase;
    let gait = distance.abs() / 13.;
    let underway = phase > 0. && phase < 1.;
    let lift = (t / 220.).min((DURATION as f32 - t) / 220.).clamp(0., 1.);
    Pose {
        x: x + distance.round() as i32,
        y: y - if underway {
            (gait.sin().abs() * 3.) as i32
        } else {
            0
        },
        facing: dir,
        stride: if underway {
            (10. * gait.sin()).round() as i32
        } else {
            0
        },
        lift: (lift * 8.) as i32,
        moving: true,
    }
}
impl Frame {
    fn rooms(&mut self) {
        self.0.fill(0xeadfc9);
        self.rect(26, 158, 1068, 342, 0xd5c7a6);
        self.rect(560, 158, 534, 342, 0xc6cec1);
        self.rect(26, 352, 533, 145, 0x899f8b);
        self.rect(560, 352, 534, 145, 0xa9baab);
        self.rect(26, 490, 1068, 12, 0x555f51);
        self.rect(26, FLOOR + 4, 1068, 108, 0xb0a38b);
        for x in (28..1094).step_by(87) {
            self.line((x, FLOOR + 4), (x - 30, 610), 1, 0x9b917d);
        }
        for y in [525, 565, 603] {
            self.rect(26, y, 1068, 1, 0x9b917d);
        }
        // Frosted dayroom windows, curtains and bench.
        for x in [64, 239] {
            self.rect(x, 218, 138, 111, 0x526d64);
            self.rect(x + 5, 223, 128, 101, 0xb4caca);
            self.rect(x + 5, 291, 128, 33, 0x91a993);
            self.rect(x + 68, 221, 4, 105, 0x657f73);
            self.rect(x + 4, 274, 129, 4, 0x657f73);
            self.rect(x - 6, 213, 14, 124, 0xa88570);
            self.rect(x + 130, 213, 14, 124, 0xa88570);
            self.rect(x - 8, 326, 153, 7, 0x707c69);
        }
        self.rect(56, 409, 335, 42, 0x826951);
        self.rect(58, 413, 331, 7, 0xb49a77);
        self.rect(48, 453, 350, 11, 0x715b47);
        for x in [68, 363] {
            self.rect(x, 464, 8, 38, 0x554c3c);
        }
        // Kitchen tiles, counter, urn and the two landing tables.
        self.rect(675, 284, 384, 122, 0xdde0cb);
        for x in (675..1059).step_by(32) {
            self.rect(x, 284, 1, 122, 0xb0b8a6);
        }
        for y in (284..406).step_by(28) {
            self.rect(675, y, 384, 1, 0xb0b8a6);
        }
        self.rect(675, 413, 384, 73, 0x869786);
        self.rect(664, 402, 403, 13, 0x5c685b);
        for x in [720, 850, 979] {
            self.rect(x, 430, 28, 4, 0x4b5a4e);
        }
        self.rect(958, 335, 52, 67, 0x869393);
        self.rect(953, 330, 62, 7, 0x465954);
        self.rect(1006, 375, 15, 5, 0x465954);
        self.rect(723, 380, 39, 22, 0xb39c77);
        for (x, y, w) in [
            (178, 527, 83),
            (309, 498, 76),
            (729, 527, 82),
            (850, 498, 79),
        ] {
            self.rect(x, y, w, 7, 0x806b51);
            self.rect(x + 5, y + 7, 5, 26, 0x725d49);
            self.rect(x + w - 10, y + 7, 5, 26, 0x725d49);
        }
    }
    fn doorway(&mut self, open: f32) {
        self.rect(520, 232, 86, 269, 0x626c59);
        self.rect(527, 239, 72, 260, 0x495c50);
        let w = (68. * (1. - 0.92 * open)) as i32;
        self.rect(529, 241, w, 256, 0x8b9b83);
        self.rect(529, 245, w, 6, 0xa0ad96);
        self.rect(529 + w - 5, 362, 4, 5, 0xe6c387);
        self.rect(519, 497, 89, 5, 0x544f40);
    }
    fn walker(&mut self, r: Resident, p: &Pose) {
        let (x, y, d) = (p.x, p.y, p.facing);
        let coat = if r == Resident::Dennis {
            0x596e82
        } else {
            0xa56753
        };
        let skin = 0xc99e7b;
        let pants = 0x495448;
        let leg = |f: &mut Frame, side: i32, step: i32| {
            let hip = (x + side * 5, y - 24);
            let knee = (hip.0 + step / 2 + d * 2, y - 12);
            let foot = (hip.0 + step, y - (step * d).max(0) / 4);
            f.line(hip, knee, 6, pants);
            f.line(knee, foot, 5, pants);
            f.rect(foot.0 - 3, foot.1 - 3, 8, 4, 0x403e35);
        };
        leg(self, -1, -p.stride);
        leg(self, 1, p.stride);
        self.rect(x - 10, y - 53, 21, 31, coat);
        self.rect(x - 7, y - 70, 16, 18, skin);
        self.rect(
            x - 8,
            y - 72,
            17,
            6,
            if r == Resident::Dennis {
                0x5d5546
            } else {
                0xbfbab0
            },
        );
        if r == Resident::Margaret {
            self.rect(x - d * 9 - 3, y - 66, 7, 8, 0xa8a396);
        }
        self.rect(x + d * 8 - 1, y - 60, 4, 4, skin);
        self.line(
            (x - 5 * d, y - 46),
            (x - 8 * d - p.stride / 2, y - 28),
            5,
            coat,
        );
        let grip = 14 + (d * 15 - 14) * p.lift / 8;
        let hand = (x + grip, y - 32 - p.lift);
        self.line((x + d * 5, y - 47), (x + d * 9, y - 32), 5, coat);
        self.line((x + d * 9, y - 32), hand, 4, skin);
        let (px, py) = if p.moving {
            (hand.0, hand.1 - 1)
        } else {
            (x + 14, y - 33)
        };
        if r == Resident::Dennis {
            self.rect(px - 16, py - 3, 32, 3, 0x53655d);
            for cx in [px - 11, px + 3] {
                self.rect(cx, py - 11, 7, 8, 0xf4edd9);
                self.rect(cx + 7, py - 9, 2, 4, 0xa99f86);
            }
        } else {
            self.rect(px - 6, py - 10, 12, 10, 0xece4cb);
            self.rect(px - 6, py - 11, 12, 2, 0x365e69);
            self.rect(px + 6, py - 8, 4, 5, 0x557578);
        }
    }
    pub(super) fn resident_view(&mut self, s: &Shift, seat: Resident) {
        self.rooms();
        let location = s.resident_room(seat);
        let selected = pose(seat, location, s.household.crossing);
        let other = if seat == Resident::Dennis {
            Resident::Margaret
        } else {
            Resident::Dennis
        };
        let second = pose(other, s.resident_room(other), s.household.crossing);
        let walking = s
            .household
            .crossing
            .map(|c| pose(c.resident, c.from, Some(c)));
        let alarm = s.fire() != Fire::Quiet;
        if alarm {
            self.rect(26, 158, 1068, 454, 0xb9c5b6);
            self.hospital(409, 240, s.fire());
            self.text(62, 462, s.muster_scene(), 2, INK);
        } else {
            let open = walking.map_or(0., |p| {
                (1. - (p.x - DOOR_X).abs() as f32 / 110.).clamp(0., 1.)
            });
            self.doorway(open);
            if (second.x < DOOR_X) == (selected.x < DOOR_X) {
                self.walker(other, &second);
            }
            self.walker(seat, &selected);
            self.rect(selected.x - 15, selected.y + 9, 30, 3, PENCIL);
            self.text(65, 182, "DAYROOM", 2, INK);
            self.text(700, 182, "KITCHEN", 2, INK);
        }
        self.rect(0, 0, W as i32, 95, INK);
        self.text(27, 19, "ST GABRIEL'S", 3, PAPER);
        self.text(28, 62, "WARD 4   /   FIRST SHIFT", 1, 0xcbd8be);
        self.text(840, 32, &s.clock(), 3, PAPER);
        self.text(28, 115, seat.name(), 3, INK);
        self.text(
            28,
            645,
            if alarm {
                "Residents are gathering outside."
            } else if selected.moving {
                "Crossing the ward"
            } else if seat == Resident::Dennis {
                "W  Carry the tea tray through the door"
            } else {
                "W  Carry the enamel mug through the door"
            },
            2,
            INK,
        );
        self.rect(0, 698, W as i32, 42, INK);
        self.text(25,716,"F1  Scout      F2  Dennis      F3  Margaret                         Esc  Save and quit",1,PAPER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_route_crosses_the_door_and_cycles_the_gait() {
        for r in [Resident::Dennis, Resident::Margaret] {
            for from in [Location::Kitchen, Location::Dayroom] {
                let at = |elapsed| {
                    pose(
                        r,
                        from,
                        Some(Crossing {
                            resident: r,
                            from,
                            elapsed,
                        }),
                    )
                };
                let start = at(0);
                let end = at(DURATION);
                assert!((start.x - DOOR_X) * (end.x - DOOR_X) < 0);
                assert_eq!(start.lift, 0);
                assert_eq!(end.lift, 0);
                let mut previous = start.x;
                let mut strides = std::collections::BTreeSet::new();
                for elapsed in (100..DURATION).step_by(50) {
                    let p = at(elapsed);
                    assert!((p.x - previous) * start.facing >= 0);
                    previous = p.x;
                    strides.insert(p.stride);
                }
                assert!(strides.len() > 10);
            }
        }
    }
}
