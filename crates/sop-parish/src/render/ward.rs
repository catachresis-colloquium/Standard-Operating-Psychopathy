use super::*;

impl Frame {
    pub(super) fn ward(&mut self, app: &App) {
        use crate::threshold::{BENCH, DOOR, Location};
        let by_door = app.location == Location::InnerDoor;
        self.0.fill(0xe5dfcd);
        // Limewash, green dado, skirting and worn linoleum of the gate room.
        self.rect(0, 68, EDGE, 228, 0xd0c7a7);
        self.rect(0, 296, EDGE, 140, 0x8f9e86);
        self.rect(0, 295, EDGE, 5, 0x5d7364);
        self.rect(0, 430, EDGE, 12, 0x566b5e);
        self.rect(0, 442, EDGE, 256, 0xb9ac90);
        for y in [459, 489, 539, 612, 694] {
            self.line((0, y), (EDGE, y), 1, 0xa2977e);
        }
        for x in (-500..1500).step_by(135) {
            self.line(((x + 388) / 2, 442), (x, 698), 1, 0xa2977e);
        }
        // Cross-bar window above the bench.
        self.rect(60, 141, 233, 135, INK);
        self.rect(67, 148, 219, 119, 0xbfcfc4);
        self.rect(67, 225, 219, 42, 0xa1b294);
        self.rect(67, 233, 219, 34, 0x90a080);
        for x in [121, 178, 233] {
            self.rect(x, 148, 5, 119, 0x61776a);
        }
        self.rect(67, 199, 219, 4, 0x61776a);
        self.rect(52, 271, 248, 8, 0x687967);
        let (bx, by, bw, _) = BENCH;
        self.rect(bx + 11, by, bw - 22, 38, 0x725e49);
        self.rect(bx + 15, by + 4, bw - 30, 13, 0xac8862);
        self.rect(bx + 15, by + 21, bw - 30, 13, 0xab8861);
        self.rect(bx, by + 42, bw, 13, 0x9f7853);
        self.rect(bx + 6, by + 55, bw - 12, 6, 0x574b40);
        for x in [bx + 23, bx + bw - 28] {
            self.rect(x, by + 61, 7, 38, INK);
        }
        let (dx, dy, dw, dh) = DOOR;
        self.rect(dx - 10, dy - 8, dw + 20, dh + 12, 0x5a6051);
        self.rect(dx, dy, dw, dh, 0x758878);
        self.rect(dx + 9, dy + 8, dw - 18, dh - 14, 0x697f71);
        self.rect(dx + 26, dy + 34, dw - 52, 94, INK);
        self.rect(dx + 31, dy + 39, dw - 62, 84, 0xb8c5b3);
        self.rect(dx + 31, dy + 100, dw - 62, 23, 0x94a687);
        for k in [0, 1, 2, 3, 4] {
            self.rect(dx + 42 + k * 27, dy + 89, 3, 34, 0x5c7163);
        }
        self.rect(dx + 31, dy + 97, dw - 62, 3, 0x5c7163);
        self.rect(dx + 28, dy + 153, 148, 32, INK);
        self.text(dx + 39, dy + 165, "PARISH GATE", 1, PAPER);
        self.rect(dx + 158, dy + 224, 9, 26, 0xc2ac74);
        self.rect(dx + 141, dy + 230, 26, 6, 0xd9c28b);
        self.rect(dx - 10, dy + dh, dw + 20, 7, 0x504f43);
        self.text(65, 313, "DAYROOM", 2, INK);
        self.rect(345, 532, 323, 49, 0xb1a083);
        self.rect(351, 538, 311, 37, 0xa99a80);
        let (x, y) = if by_door { (507, 503) } else { (185, 487) };
        self.rect(x - 12, y - 12, 24, 24, PAPER);
        self.rect(x - 9, y - 9, 18, 18, PENCIL);
        self.text(x - 20, y + 24, "SCOUT", 1, INK);
        self.rect(0, 0, W as i32, 68, INK);
        self.text(24, 14, "ST GABRIEL'S", 3, PAPER);
        self.text(26, 46, "WARD 4  /  DAYROOM ENTRANCE", 1, 0xcbdbbd);
        self.rect(EDGE, 68, W as i32 - EDGE, 630, 0xe5dfcd);
        self.rect(EDGE, 68, 2, 630, INK);
        let sx = EDGE + 22;
        self.text(sx, 100, "Field book", 2, INK);
        self.text(
            sx,
            145,
            &format!("{} observed hexes", app.survey.observed.len()),
            1,
            INK,
        );
        self.text(
            sx,
            168,
            &format!("{} pencil segments", app.ink.segments().len()),
            1,
            INK,
        );
        self.rect(sx, 206, 298, 241, 0xc9bea5);
        self.rect(sx + 3, 209, 292, 235, PAPER);
        let mini = |(x, y): (f32, f32)| {
            (
                sx + 149 + (x * 0.42).round() as i32,
                327 + (y * 0.42).round() as i32,
            )
        };
        for t in &app.map {
            let (x, y) = mini(centre(t.hex));
            self.rect(
                x - 2,
                y - 2,
                5,
                5,
                if app.survey.observed.contains(&t.hex) {
                    0x226e73
                } else {
                    0xcac5ad
                },
            );
        }
        for &(a, b) in app.ink.segments() {
            self.line(
                mini((a.0.into(), a.1.into())),
                mini((b.0.into(), b.1.into())),
                2,
                PENCIL,
            );
        }
        self.text(
            sx,
            488,
            if by_door {
                "At the latch"
            } else {
                "At the bench"
            },
            2,
            INK,
        );
        self.text(
            sx,
            536,
            if by_door {
                "E / click gate   Step outside"
            } else {
                "E / click gate   Walk to door"
            },
            1,
            INK,
        );
        if by_door {
            self.text(sx, 563, "Click bench      Return to dayroom", 1, INK);
        }
        self.rect(0, 698, W as i32, 42, INK);
        self.text(20, 715, &app.status, 1, PAPER);
    }
}
