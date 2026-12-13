//! Authored grounds outside the dayroom entrance. Site input never goes to the ward worker.
use crate::Room;
use bevy_ecs::prelude::Resource;
use sop_ward::{SiteLayer, traverse_site_door};

pub const COLUMNS: u8 = 18;
pub const ROWS: u8 = 12;
pub const THRESHOLD: Cell = Cell(8, 6);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cell(pub u8, pub u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Surface {
    Lawn,
    Building,
    Path,
    Road,
    Entrance,
}

impl Cell {
    pub fn surface(self) -> Surface {
        let Self(x, y) = self;
        if self == THRESHOLD {
            Surface::Entrance
        } else if (3..=13).contains(&x) && (1..=5).contains(&y) {
            Surface::Building
        } else if y >= 9 {
            Surface::Road
        } else if (x == 8 && (6..=8).contains(&y)) || (y == 6 && (7..=9).contains(&x)) {
            Surface::Path
        } else {
            Surface::Lawn
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Projection {
    Plan,
    Isometric,
}

impl Projection {
    /// Logical framebuffer centres. Both projections use the same cell coordinates.
    pub fn centre(self, Cell(col, row): Cell) -> (usize, usize) {
        let (x, y) = (usize::from(col), usize::from(row));
        match self {
            Self::Plan => (53 + 22 * x, 62 + 12 * y),
            Self::Isometric => (189 + 13 * x - 13 * y, 51 + 5 * (x + y)),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SiteKey {
    Door,
    Project,
    North,
    South,
    West,
    East,
}

#[derive(Resource, Clone, Debug, Eq, PartialEq)]
pub struct Site {
    pub layer: SiteLayer,
    pub projection: Projection,
    pub cell: Cell,
}

impl Default for Site {
    fn default() -> Self {
        Self {
            layer: SiteLayer::WardCutaway,
            projection: Projection::Plan,
            cell: THRESHOLD,
        }
    }
}

impl Site {
    pub fn outside(&self) -> bool {
        self.layer == SiteLayer::Grounds
    }

    pub fn at_door(&self, room: Room) -> bool {
        match self.layer {
            SiteLayer::WardCutaway => room == Room::Dayroom,
            SiteLayer::Grounds => self.cell == THRESHOLD,
        }
    }

    pub fn press(&mut self, key: SiteKey, room: Room) {
        if key == SiteKey::Door {
            if self.at_door(room) {
                self.layer = traverse_site_door(self.layer);
            }
            return;
        }
        if !self.outside() {
            return;
        }
        let Cell(x, y) = self.cell;
        let dest = match key {
            SiteKey::Project => {
                self.projection = match self.projection {
                    Projection::Plan => Projection::Isometric,
                    Projection::Isometric => Projection::Plan,
                };
                return;
            }
            SiteKey::North => Cell(x, y.saturating_sub(1)),
            SiteKey::South => Cell(x, (y + 1).min(ROWS - 1)),
            SiteKey::West => Cell(x.saturating_sub(1), y),
            SiteKey::East => Cell((x + 1).min(COLUMNS - 1), y),
            SiteKey::Door => return,
        };
        if dest.surface() != Surface::Building {
            self.cell = dest;
        }
    }
}
