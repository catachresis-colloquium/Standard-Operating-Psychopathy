use super::*;
use crate::{
    Location,
    residents::Resident,
    shift::{Fire, Shift},
};

impl Frame {
    pub(super) fn hospital(&mut self, x: i32, y: i32, fire: Fire) {
        self.rect(x, y, 294, 108, 0xb6c5bf);
        self.rect(x, y + 81, 294, 27, 0x909e84);
        for (i, height) in [38, 49, 57, 43, 35].into_iter().enumerate() {
            let left = x + 12 + 54 * i as i32;
            let roof = y + 86 - height;
            self.rect(left, roof, 51, height, 0x827f72);
            self.rect(left - 2, roof - 3, 55, 4, 0x5a635c);
            for win in 0..4 {
                self.rect(left + 4 + win * 12, roof + 9, 6, 9, 0xcccebc);
            }
            let burns = match fire {
                Fire::Hospital => true,
                Fire::Wing => i == 2 || i == 3,
                _ => false,
            };
            if burns {
                for dx in [7, 18, 33, 41] {
                    self.line(
                        (left + dx - 4, roof + 5),
                        (left + dx + 2, roof - 11 - dx % 7),
                        5,
                        0xa8502a,
                    );
                    self.line(
                        (left + dx, roof + 3),
                        (left + dx + 2, roof - 5),
                        3,
                        0xe7ab59,
                    );
                }
            }
            if burns || (fire == Fire::Smoke && i == 2) {
                for j in 0..4 {
                    self.rect(left + 18 + j * 4, roof - 8 - j * 4, 8 + j * 3, 5, 0x67726c);
                }
            }
        }
    }

    pub(super) fn shift_room(&mut self, app: &App, s: &Shift) {
        if matches!(app.location, Location::Kitchen | Location::Muster) {
            self.0.fill(PAPER);
            self.rect(0, 68, EDGE, 380, 0xc8c9ae);
            self.rect(0, 448, EDGE, 250, 0xb6ae96);
            if app.location == Location::Kitchen {
                self.rect(65, 218, 341, 13, 0x6a715e);
                self.rect(96, 198, 36, 20, 0xa08463);
                self.rect(93, 194, 42, 5, 0x76462d);
                self.rect(105, 203, 18, 8, 0xffdfac);
                self.rect(320, 350, 341, 14, 0x6a715e);
                self.rect(329, 364, 322, 90, 0x819485);
                self.rect(495, 284, 51, 66, 0x8a958b);
                self.rect(491, 277, 59, 9, INK);
                self.rect(542, 329, 20, 6, INK);
                self.text(76, 165, "BISCUIT TIN", 1, INK);
                self.text(461, 237, "TEA URN", 2, INK);
            } else {
                self.hospital(211, 198, s.fire());
                self.text(266, 327, "ST GABRIEL'S", 2, INK);
                self.rect(45, 390, 675, 4, 0x766e60);
            }
        } else {
            self.ward(app);
        }
        if app.location == s.dennis_room() || app.location == Location::Muster {
            self.standing(Resident::Dennis, 355, 485);
        }
        if app.location == s.margaret_room() || app.location == Location::Muster {
            self.standing(Resident::Margaret, 120, 461);
        }
        if app.location == Location::Dayroom {
            // Seated at the bench.
            self.rect(219, 246, 38, 44, 0xb68d70);
            self.rect(217, 240, 41, 12, 0x55493b);
            self.rect(211, 290, 54, 103, 0x88788a);
            for x in [219, 245] {
                self.rect(x, 390, 16, 60, INK);
                self.rect(x, 448, 24, 10, INK);
            }
            self.text(210, 469, "Resident", 1, INK);
        }
        self.rect(0, 0, W as i32, 68, INK);
        self.text(24, 14, "ST GABRIEL'S", 3, PAPER);
        self.text(
            26,
            47,
            match app.location {
                Location::Kitchen => "WARD 4  /  KITCHEN",
                Location::Muster => "PARISH GATE  /  MUSTER POINT",
                Location::InnerDoor => "WARD 4  /  INNER DOOR",
                _ => "WARD 4  /  DAYROOM",
            },
            1,
            0xcbdbbd,
        );
        self.rect(0, 584, EDGE, 114, PAPER);
        self.text(
            22,
            604,
            match app.location {
                Location::Kitchen => s.kitchen_scene(),
                Location::Muster => s.muster_scene(),
                Location::InnerDoor => "The gate opens onto the parish.",
                _ => s.dayroom_scene(),
            },
            1,
            INK,
        );
        self.text(22, 642, s.cue(app.location, app.survey.scout), 1, INK);
        self.rect(EDGE, 68, W as i32 - EDGE, 630, 0xe5dfcd);
        let x = EDGE + 16;
        self.text(
            x,
            96,
            if s.ended {
                "Handover signed"
            } else {
                "Morning shift"
            },
            2,
            INK,
        );
        self.text(x, 144, &s.clock(), 3, INK);
        self.text(x, 202, s.errand(), 1, INK);
        self.text(x, 246, "Scout's notebook", 2, INK);
        let mut row = 288;
        for note in s.heard() {
            let mut line = String::new();
            for word in note.split_whitespace() {
                if line.len() + word.len() + 1 > 37 {
                    self.text(x, row, &line, 1, INK);
                    row += 16;
                    line.clear();
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
            self.text(x, row, &line, 1, INK);
            row += 31;
        }
        if !s.ended {
            self.text(x, 505, "D  Speak to Dennis", 1, INK);
            self.text(x, 526, "M  Speak to Margaret", 1, INK);
            self.text(x, 547, "R  Dayroom / kitchen", 1, INK);
            self.text(x, 568, "E  Use gate     Click bench to sit", 1, INK);
            self.text(x, 589, "Space  Wait     Esc  Save and quit", 1, INK);
        }
        self.text(
            x,
            633,
            &format!(
                "{} surveyed    {} pencil marks",
                app.survey.observed.len(),
                app.ink.segments().len()
            ),
            1,
            INK,
        );
        self.rect(0, 698, W as i32, 42, INK);
        self.text(20, 716, &app.status, 1, PAPER);
    }

    pub(super) fn shift_outside(&mut self, app: &App, s: &Shift) {
        let x = EDGE + 16;
        self.rect(EDGE + 2, 350, W as i32 - EDGE - 2, 265, 0xe5dfcd);
        self.text(x, 363, &format!("Watch   {}", s.clock()), 2, INK);
        self.hospital(x, 400, s.fire());
        self.text(x, 520, "St Gabriel's, across the parish", 1, INK);
        let sight = s.fire().sight();
        if !sight.is_empty() {
            self.rect(0, 68, EDGE, 34, 0x504d40);
            self.text(20, 81, sight, 1, PAPER);
        }
        self.text(
            x,
            550,
            if app.survey.scout == crate::shift::SAMS {
                "B  Ask Sam for the tea"
            } else {
                "Sam's Mini-Market: one hex east of gate"
            },
            1,
            INK,
        );
        self.text(x, 598, "F2  Dennis    F3  Margaret", 1, INK);
        self.text(x, 574, "Space  Linger    Esc  Save and quit", 1, INK);
        self.rect(0, 698, W as i32, 42, INK);
        self.text(16, 705, s.cue(app.location, app.survey.scout), 1, PAPER);
        self.text(16, 724, &app.status, 1, PAPER);
    }
}
