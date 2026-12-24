use crate::body::hash1;

use super::any_finite;

#[kani::proof]
#[kani::unwind(4)]
fn hash1_half_open_unit_interval() {
    let h = hash1([
        any_finite(-1e6, 1e6),
        any_finite(-1e6, 1e6),
        any_finite(-1e6, 1e6),
    ]);
    assert!(h >= 0.0 && h < 1.0);
}
