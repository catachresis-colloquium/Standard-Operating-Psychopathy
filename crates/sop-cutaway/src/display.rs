//! Side elevation in logical pixels. Only the released room is furnished.
use crate::{
    Room, Scene,
    site::{COLUMNS, Cell, Projection, ROWS, Site, SiteKey, Surface},
};
use bevy_app::{App, Update};
use bevy_ecs::prelude::*;
use font8x8::{BASIC_FONTS, UnicodeFonts};

pub const WIDTH: usize = 480;
pub const HEIGHT: usize = 280;
#[derive(Resource)]
pub struct Page(pub Scene);
#[derive(Resource)]
pub struct Canvas(pub Vec<u32>);
#[derive(Resource, Default)]
pub struct Controls {
    pub pressed: Option<Intent>,
    pub site_key: Option<SiteKey>,
    pub send: Option<Intent>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Walk,
    Search,
    Take,
}
impl Intent {
    pub fn byte(self) -> u8 {
        match self {
            Self::Walk => b'w',
            Self::Search => b's',
            Self::Take => b't',
        }
    }
}
pub fn cutaway(scene: Scene) -> App {
    let mut app = App::new();
    app.insert_resource(Page(scene))
        .insert_resource(Canvas(vec![0; WIDTH * HEIGHT]))
        .init_resource::<Controls>()
        .init_resource::<Site>()
        .add_systems(Update, (choose, paint).chain());
    app
}
fn choose(page: Res<Page>, mut site: ResMut<Site>, mut controls: ResMut<Controls>) {
    let pressed = controls.pressed.take();
    controls.send = None;
    if let Some(key) = controls.site_key.take() {
        site.press(key, page.0.room);
        return;
    }
    if site.outside() {
        return;
    }
    controls.send = pressed.filter(|intent| match intent {
        Intent::Walk => page.0.walk,
        Intent::Search => page.0.search,
        Intent::Take => page.0.take,
    });
}
impl Canvas {
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32) {
        for row in self.0.as_chunks_mut::<WIDTH>().0.iter_mut().skip(y).take(h) {
            row[x..x + w].fill(color);
        }
    }
    fn text(&mut self, x: usize, y: usize, value: &str, color: u32) {
        for (i, ch) in value.chars().enumerate() {
            let Some(glyph) = BASIC_FONTS.get(ch) else {
                continue;
            };
            for (dy, bits) in glyph.iter().enumerate() {
                for dx in 0..8 {
                    if bits & (1 << dx) != 0 {
                        self.rect(x + 8 * i + dx, y + dy, 1, 1, color);
                    }
                }
            }
        }
    }
    fn wall(&mut self, x: usize, w: usize, plaster: u32, dado: u32) {
        self.rect(x, 60, w, 107, plaster);
        self.rect(x, 122, w, 3, 0xa69f88);
        self.rect(x, 125, w, 42, dado);
        self.rect(x, 161, w, 6, 0x3c403b);
    }
    fn window(&mut self, x: usize) {
        self.rect(x, 72, 49, 47, 0x373e3a);
        self.rect(x + 3, 75, 43, 41, 0xc3d4ba);
        self.rect(x + 6, 80, 36, 5, 0xd8e0c8);
        self.rect(x + 24, 75, 3, 41, 0x676f61);
        self.rect(x + 3, 94, 43, 3, 0x676f61);
        self.rect(x - 3, 118, 55, 3, 0xb4ac8e);
    }
    fn dayroom(&mut self, paper: bool) {
        self.wall(18, 211, 0xa5a287, 0x657568);
        self.window(31);
        self.rect(122, 78, 81, 45, 0x544738);
        self.rect(125, 81, 75, 39, 0xae8357);
        self.rect(127, 83, 71, 2, 0xb88e60);
        if paper {
            self.rect(152, 85, 19, 25, 0xebe3c8);
            self.rect(160, 87, 2, 2, 0x845245);
        }
        self.rect(31, 137, 67, 8, 0x6e5443);
        self.rect(28, 148, 73, 5, 0x8e7256);
        self.rect(32, 153, 4, 11, 0x483e34);
        self.rect(92, 153, 4, 11, 0x483e34);
    }
    fn kitchen(&mut self) {
        self.wall(235, 227, 0xb6afa1, 0x797f70);
        for x in (241..361).step_by(16) {
            self.rect(x, 106, 1, 16, 0x9a9e8d);
        }
        self.rect(241, 113, 120, 1, 0x9a9e8d);
        self.rect(248, 126, 70, 5, 0xd4c7ae);
        self.rect(252, 131, 5, 33, 0x5a5146);
        self.rect(309, 131, 5, 33, 0x5a5146);
        self.rect(259, 116, 25, 10, 0x9b6e54);
        self.rect(257, 114, 29, 3, 0xc9ad81);
        self.rect(377, 77, 53, 88, 0x5e5146);
        self.rect(381, 81, 45, 82, 0x806d55);
        self.rect(387, 87, 32, 28, 0x74604d);
        self.rect(387, 121, 32, 34, 0x74604d);
        self.rect(416, 119, 5, 2, 0xe1c98e);
    }
    fn resident(&mut self, x: usize) {
        self.rect(x - 6, 159, 20, 4, 0x474940);
        self.rect(x, 123, 10, 11, 0xbda58a);
        self.rect(x, 121, 10, 4, 0x514d45);
        self.rect(x - 3, 135, 15, 15, 0x465f6a);
        self.rect(x + 9, 137, 4, 11, 0x536c76);
        self.rect(x - 1, 150, 5, 11, 0x394445);
        self.rect(x + 6, 150, 5, 11, 0x394445);
    }
}
fn paint(page: Res<Page>, site: Res<Site>, mut surface: ResMut<Canvas>) {
    if !page.is_changed() && !site.is_changed() {
        return;
    }
    let s = &page.0;
    let c = &mut *surface;
    if site.outside() {
        paint_grounds(c, &site);
        return;
    }
    c.0.fill(0x202924);
    c.text(18, 14, "ST GABRIEL'S", 0xe1ddc8);
    c.text(302, 14, "WARD 4  /  MORNING", 0xbac1ad);
    c.rect(18, 33, 444, 1, 0x697269);
    c.text(18, 44, "01   DAYROOM", 0xd8d3b9);
    c.text(235, 44, "02   KITCHEN & PANTRY", 0xd8d3b9);
    c.wall(18, 211, 0x343e38, 0x303a33);
    c.wall(235, 227, 0x343e38, 0x303a33);
    match s.room {
        Room::Dayroom => {
            c.dayroom(s.board == Some(true));
            // The dayroom entrance is distinct from the kitchen pantry.
            c.rect(200, 126, 18, 39, 0x443e34);
            c.rect(202, 129, 14, 36, 0x917959);
            c.rect(204, 144, 3, 2, 0xf0ce87);
            c.resident(110);
        }
        Room::Kitchen => {
            c.kitchen();
            c.resident(340);
        }
    }
    c.rect(14, 167, 452, 6, 0xa49a7d);
    c.rect(14, 173, 452, 5, 0x5f5948);
    c.text(18, 190, "DENNIS", 0xcdb686);
    c.text(18, 210, s.observation(), 0xf1ebd8);
    c.rect(18, 235, 444, 1, 0x697269);
    if s.walk {
        c.text(18, 250, "[W] WALK", 0xe2ddc5);
    }
    if site.at_door(s.room) {
        c.text(124, 250, "[E] STEP OUTSIDE", 0xe2ddc5);
    }
    if s.search {
        c.text(124, 250, "[S] SEARCH TIN", 0xe2ddc5);
    }
    if s.take {
        c.text(285, 250, "[T] TAKE KEY", 0xf0ce87);
    }
}

fn paint_grounds(c: &mut Canvas, site: &Site) {
    c.0.fill(0x202924);
    c.text(18, 14, "ST GABRIEL'S  /  GROUNDS", 0xe1ddc8);
    let label = match site.projection {
        Projection::Plan => "PLAN",
        Projection::Isometric => "ISOMETRIC",
    };
    c.text(345, 14, label, 0xbac1ad);
    c.rect(18, 33, 444, 1, 0x697269);
    for row in 0..ROWS {
        for col in 0..COLUMNS {
            let cell = Cell(col, row);
            let (x, y) = site.projection.centre(cell);
            let color = match cell.surface() {
                Surface::Lawn => 0x647b58,
                Surface::Building => 0xa69a83,
                Surface::Path => 0xb8a583,
                Surface::Road => 0x586164,
                Surface::Entrance => 0xe6bb62,
            };
            match site.projection {
                Projection::Plan => c.rect(x - 10, y - 5, 21, 11, color),
                Projection::Isometric => {
                    for dy in 0..9usize {
                        let half = 12 - 3 * dy.abs_diff(4);
                        c.rect(x - half, y + dy - 4, 2 * half + 1, 1, color);
                    }
                }
            }
        }
    }
    let (x, y) = site.projection.centre(site.cell);
    c.rect(x - 2, y - 5, 5, 3, 0xbda58a);
    c.rect(x - 3, y - 2, 7, 5, 0x354e68);
    c.text(18, 201, "DENNIS  /  ST GABRIEL'S ENTRANCE", 0xe1ddc8);
    if site.cell == crate::site::THRESHOLD {
        c.text(18, 221, "[E] ENTER DAYROOM", 0xf0ce87);
    } else {
        c.text(
            18,
            221,
            "Return to the ochre entrance to go indoors.",
            0xbac1ad,
        );
    }
    c.text(18, 250, "[ARROWS] WALK     [P] CHANGE PROJECTION", 0xe2ddc5);
}
