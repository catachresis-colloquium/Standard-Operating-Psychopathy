#[cfg(creusot)]
use creusot_std::prelude::*;

#[cfg_attr(creusot, ensures(result == (-4 <= q@ && q@ <= 4 && -4 <= r@ && r@ <= 4 && -4 <= q@ + r@ && q@ + r@ <= 4)))]
pub fn inside(q: i16, r: i16) -> bool {
    q >= -4 && q <= 4 && r >= -4 && r <= 4 && q + r >= -4 && q + r <= 4
}
#[cfg_attr(creusot, ensures(45 <= result@ && result@ <= 260))]
#[cfg_attr(creusot, ensures(45 <= requested@ && requested@ <= 260 ==> result@ == requested@))]
pub fn zoom(requested: i16) -> i16 {
    if requested < 45 {
        45
    } else if requested > 260 {
        260
    } else {
        requested
    }
}
/// A successful append gets one fresh slot inside the fixed file budget.
#[cfg_attr(creusot, ensures(match result {
    Some(next) => a && b && next@ == count@ + 1 && next@ <= 1024,
    None => !a || !b || count@ >= 1024
}))]
pub fn next_ink_len(count: usize, a: bool, b: bool) -> Option<usize> {
    if count < 1024 && a && b {
        Some(count + 1)
    } else {
        None
    }
}
