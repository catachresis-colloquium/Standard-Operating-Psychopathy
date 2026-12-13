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
    let gait = distance.abs() / 34.;
    let underway = phase > 0. && phase < 1.;
    let lift = (t / 220.).min((DURATION as f32 - t) / 220.).clamp(0., 1.);
    Pose {
        x: x + distance.round() as i32,
        y: y - if underway {
            (gait.sin().abs() * 6.) as i32
        } else {
            0
        },
        facing: dir,
        stride: if underway {
            (24. * gait.sin()).round() as i32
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
        // Kitchen tiles, counter, urn and biscuit tin.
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
        self.rect(720, 376, 45, 5, 0x76462d);
        self.rect(733, 386, 17, 8, 0xffdfac);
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
    // Adult height 216 px. The counter is 96 px high and the urn is 72 px.
    pub(super) fn standing(&mut self, r: Resident, x: i32, y: i32) {
        self.walker(
            r,
            &Pose {
                x,
                y,
                facing: 1,
                stride: 0,
                lift: 0,
                moving: false,
            },
        );
        self.text(x - 30, y + 12, r.name(), 1, INK);
    }

    fn walker(&mut self, r: Resident, p: &Pose) {
        let (x, y, d) = (p.x, p.y, p.facing);
        let dennis = r == Resident::Dennis;
        let coat = if dennis { 0x596e82 } else { 0xa56753 };
        let hair = if dennis { 0x51493f } else { 0xe4dbc2 };
        let skin = 0xc99e7b;
        let pants = 0x394849;
        self.rect(x - 37, y - 2, 74, 6, 0x84765e);
        for side in [-1, 1] {
            let step = side * p.stride;
            let hip = (x + side * 12, y - 81);
            let knee = (hip.0 + step / 2 + d * 6, y - 44);
            let foot = (hip.0 + step, y - 9 - (step * d).max(0) / 3);
            self.line(hip, knee, 17, pants);
            self.line(knee, foot, 14, pants);
            self.rect(foot.0 - 12 + d * 4, foot.1 - 3, 25, 12, 0x302f2d);
        }
        self.rect(x - 25, y - 163, 50, 90, coat);
        self.rect(x - 12, y - 171, 23, 16, skin);
        self.rect(x - 6 + 10 * d, y - 155, 12, 70, 0xe1d5b4);
        for row in 0..4 {
            self.rect(x + 10 * d, y - 145 + row * 15, 3, 3, INK);
        }
        self.rect(x - 19, y - 211, 39, 42, skin);
        self.rect(x - 21, y - 216, 43, 12, hair);
        self.rect(x - 16 * d - 5, y - 208, 11, 24, hair);
        self.rect(x + 20 * d - 4, y - 190, 8, 7, skin);
        self.rect(x + 11 * d - 3, y - 196, 5, 5, INK);
        self.rect(x + 10 * d - 4, y - 177, 10, 3, 0x864a3d);
        if dennis {
            self.rect(x + 10 * d - 10, y - 201, 20, 14, INK);
            self.rect(x + 10 * d - 7, y - 198, 14, 8, 0xacc2bb);
            self.rect(x + 12 * d - 2, y - 197, 4, 6, INK);
            self.rect(x + 9 * d - 10, y - 182, 20, 4, hair);
        } else {
            self.rect(x - 21 * d - 8, y - 207, 16, 22, hair);
        }
        let elbow = (x - 24 * d - p.stride / 2, y - 124);
        self.line((x - 19 * d, y - 154), elbow, 15, coat);
        self.line(elbow, (x - 23 * d - p.stride, y - 91), 13, coat);
        self.rect(x - 23 * d - p.stride - 6, y - 90, 13, 13, skin);
        let hand = (x + 43 * d, y - 96 - 3 * p.lift);
        self.line((x + 18 * d, y - 153), (x + 27 * d, y - 113), 15, coat);
        self.line((x + 27 * d, y - 113), hand, 12, skin);
        let (px, py) = hand;
        if dennis {
            self.rect(px - 34, py - 4, 68, 5, 0x364c4a);
            for cx in [px - 25, px + 7] {
                self.rect(cx, py - 22, 17, 18, 0xf4edd9);
                self.rect(cx + 17, py - 19, 5, 9, 0xa99f86);
            }
        } else {
            self.rect(px - 10, py - 19, 20, 20, 0xece4cb);
            self.rect(px - 10, py - 21, 20, 4, 0x365e69);
            self.rect(px + 10, py - 15, 6, 10, 0x557578);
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
    fn a_resident_towers_over_the_urn_and_tin() {
        let mut f = Frame::new();
        f.rooms();
        let height =
            |pixels: &[u32], color| pixels.chunks(W).filter(|row| row.contains(&color)).count();
        let urn = height(&f.0, 0x869393);
        let tin =
            f.0.chunks(W)
                .map(|row| row.iter().filter(|&&c| c == 0xb39c77).count())
                .max()
                .unwrap();
        let before = f.0.clone();
        f.standing(Resident::Dennis, 890, 531);
        let adult =
            f.0.chunks(W)
                .zip(before.chunks(W))
                .filter(|(a, b)| a != b)
                .count();
        assert!(urn > 0 && tin > 0 && adult >= 3 * urn && adult >= 5 * tin);
    }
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
