use super::{cell, chance, float, step, whole};

fn on_a_grid() -> f32 {
    let n: i8 = kani::any();
    f32::from(n) * 0.0625
}

#[kani::proof]
fn chance_is_a_share_under_one() {
    let own = chance(kani::any(), kani::any(), kani::any());
    assert!(own >= 0.0 && own < 1.0);
}

#[kani::proof]
fn whole_is_the_greatest_count_not_over_the_value() {
    let value: f32 = kani::any();
    let most = usize::from(kani::any::<u8>());
    let own = whole(value, most);
    assert!(own <= most);
    assert!(own == 0 || float(own) <= value);
    assert!(own == most || !(value >= float(own + 1)));
}

#[kani::proof]
fn cell_is_the_floor() {
    let value: f32 = kani::any();
    kani::assume(value >= -30_000.0 && value <= 30_000.0);
    let own = i16::try_from(cell(value)).map_or(f32::NAN, f32::from);
    assert!(own <= value && value < own + 1.0);
}

#[kani::proof]
#[kani::solver(kissat)]
fn step_is_a_share() {
    let (from, to) = (on_a_grid(), on_a_grid());
    kani::assume(from != to);
    let own = step(from, to, on_a_grid());
    assert!(own >= 0.0 && own <= 1.0);
}
