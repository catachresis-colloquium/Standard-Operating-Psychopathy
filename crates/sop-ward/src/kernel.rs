//! Leaf functions called by the ward. Pearlite contracts are obligations,
//! not proof results. See verification/README.md for the separate verifier.
#[cfg(creusot)]
use creusot_std::prelude::*;

/// The corkboard is directly observable only from the dayroom.
#[cfg_attr(creusot, ensures(in_dayroom ==> result == Some(occupied)))]
#[cfg_attr(creusot, ensures(!in_dayroom ==> result == None))]
pub fn visible_board(in_dayroom: bool, occupied: bool) -> Option<bool> {
    if in_dayroom { Some(occupied) } else { None }
}

/// One round, not one ration per person. A failed attempt spends nothing.
#[cfg_attr(creusot, ensures(match result {
    Some(left) => open && cups && left@ + 1 == rations@,
    None => !open || !cups || rations@ == 0
}))]
pub fn brew(rations: u8, open: bool, cups: bool) -> Option<u8> {
    if open && cups && rations > 0 {
        Some(rations - 1)
    } else {
        None
    }
}

/// 0 morning, 1 afternoon, 2 night, 3 close. No wrap at the boundary.
#[cfg_attr(creusot, ensures(margaret && dennis && phase@ < 3 ==> result@ == phase@ + 1))]
#[cfg_attr(creusot, ensures(!margaret || !dennis || phase@ >= 3 ==> result@ == phase@))]
pub fn advance(phase: u8, margaret: bool, dennis: bool) -> u8 {
    if phase < 3 && margaret && dennis {
        phase + 1
    } else {
        phase
    }
}

/// The two authored layers connected by the St Gabriel's entrance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteLayer {
    Grounds,
    WardCutaway,
}

/// Crossing the authored doorway changes layers in both directions.
#[cfg_attr(creusot, ensures(layer == SiteLayer::Grounds ==> result == SiteLayer::WardCutaway))]
#[cfg_attr(creusot, ensures(layer == SiteLayer::WardCutaway ==> result == SiteLayer::Grounds))]
pub fn traverse_site_door(layer: SiteLayer) -> SiteLayer {
    match layer {
        SiteLayer::Grounds => SiteLayer::WardCutaway,
        SiteLayer::WardCutaway => SiteLayer::Grounds,
    }
}

/// Count distinct observation tickets for this *pair*, never confidence.
#[cfg_attr(creusot, ensures(a@ == b@ ==> result@ == 1))]
#[cfg_attr(creusot, ensures(a@ != b@ ==> result@ == 2))]
pub fn sightings(a: usize, b: usize) -> u8 {
    if a == b { 1 } else { 2 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stock_and_phase_boundary() {
        for n in 0..=u8::MAX {
            for a in [false, true] {
                for b in [false, true] {
                    let cost = brew(n, a, b);
                    assert_eq!(cost.is_some(), a && b && n != 0);
                    if let Some(left) = cost {
                        assert_eq!(left.checked_add(1), Some(n));
                    }
                    assert_eq!(advance(n, a, b) - n, u8::from(a && b && n < 3));
                }
            }
        }
        for id in [0, 1, usize::MAX] {
            assert_eq!(sightings(id, id), 1);
            assert_eq!(sightings(id, !id), 2);
        }
    }

    #[test]
    fn the_site_door_connects_the_same_two_ends() {
        assert_eq!(
            traverse_site_door(SiteLayer::Grounds),
            SiteLayer::WardCutaway
        );
        assert_eq!(
            traverse_site_door(SiteLayer::WardCutaway),
            SiteLayer::Grounds
        );
    }
}
