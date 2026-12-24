use super::{fract, heart, round_cone, sign};

#[test]
fn sign_of_zero_is_zero() {
    for (x, want) in [(0.0, 0.0), (-0.0, 0.0), (1e-30, 1.0), (-1e-30, -1.0)] {
        assert_eq!(sign(x).partial_cmp(&want), Some(core::cmp::Ordering::Equal));
    }
}

#[test]
fn fract_of_a_tiny_negative_stays_below_one() {
    let got = fract(-1e-12);
    assert!(got > 0.999 && got < 1.0, "{got}");
}

fn exactly(got: f32, want: f32) {
    assert_eq!(got.to_bits(), want.to_bits(), "{got} not {want}");
}

#[test]
fn a_heart_on_its_dividing_line_takes_the_lower_branch() {
    exactly(heart([0.0625, 0.9375]), -0.088_388_346);
    exactly(heart([0.25, 0.25]), 0.0);
}

#[test]
fn a_round_cone_on_a_dividing_cone_takes_the_side_not_an_end() {
    let (a, b) = ([-0.125, -0.5, -0.1875], [0.0625, 0.375, 0.125]);
    let far = round_cone([0.75, -0.625, -0.375], a, b, 0.1875, 0.875);
    exactly(far, 0.4375);
    let (a, b) = ([0.0, -0.5, -0.5], [0.3125, 0.8125, 0.5625]);
    let near = round_cone([0.0, -0.875, 0.0], a, b, 0.125, 0.0625);
    exactly(near, 0.500_000_06);
}
