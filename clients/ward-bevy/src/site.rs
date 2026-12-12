pub use sop_ward::SiteLayer as Place;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    TopDown,
    Isometric,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub x: u8,
    pub y: u8,
}

/// The authoritative, contract-bearing Rust kernel decides which layer the
/// doorway reaches. This module owns only its visual cell coordinates.
pub fn doorway_destination(place: Place) -> Place {
    sop_ward::traverse_site_door(place)
}

pub fn doorway_cell(place: Place) -> Cell {
    match place {
        Place::Grounds => Cell { x: 8, y: 6 },
        Place::WardCutaway => Cell { x: 10, y: 7 },
    }
}

/// Project one discrete cell centre into the selected screen plane.
pub fn tile_position(projection: Projection, width: u8, height: u8, x: u8, y: u8) -> (f32, f32) {
    match projection {
        Projection::TopDown => (
            (f32::from(x) - (f32::from(width) - 1.0) / 2.0) * 38.0,
            ((f32::from(height) - 1.0) / 2.0 - f32::from(y)) * 38.0,
        ),
        Projection::Isometric => (
            (f32::from(x) - f32::from(y)) * 32.0 - (f32::from(width) - f32::from(height)) * 16.0,
            (f32::from(width) + f32::from(height) - 2.0) * 8.0
                - (f32::from(x) + f32::from(y)) * 16.0,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn door_links_both_places_reciprocally() {
        assert_eq!(
            doorway_destination(doorway_destination(Place::Grounds)),
            Place::Grounds
        );
        assert_eq!(doorway_cell(Place::Grounds), Cell { x: 8, y: 6 });
        assert_eq!(doorway_cell(Place::WardCutaway), Cell { x: 10, y: 7 });
    }

    #[test]
    fn projections_preserve_a_cell_but_change_its_screen_position() {
        let top = tile_position(Projection::TopDown, 18, 12, 8, 6);
        let iso = tile_position(Projection::Isometric, 18, 12, 8, 6);
        assert_ne!(top, iso);
        assert_eq!(
            tile_position(Projection::TopDown, 12, 8, 0, 0),
            (-209.0, 133.0)
        );
    }
}
