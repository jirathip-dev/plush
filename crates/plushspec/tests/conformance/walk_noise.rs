use super::walk_grounds::{DT, SPOT, TURN_FROM, TURN_TO, grounds, stances};
use super::{Checked, Figure, walk_fixture};
use plushspec::walk::{Ground, Stance};

fn ulp(x: f32, away: bool) -> f32 {
    let bits = x.to_bits();
    f32::from_bits(if away { bits + 1 } else { bits - 1 })
}

fn nudged([x, z]: [f32; 2]) -> impl Iterator<Item = ([f32; 2], f32)> {
    [false, true].into_iter().flat_map(move |away| {
        let (near_x, near_z) = (ulp(x, away), ulp(z, away));
        [
            ([near_x, z], DT),
            ([x, near_z], DT),
            ([x, z], ulp(DT, away)),
        ]
    })
}

fn ik_degrees(stance: &Stance) -> [f32; 6] {
    let p = &stance.pose;
    let ([lx, lz], [rx, rz]) = (p.leg_l, p.leg_r);
    [lx, lz, rx, rz, p.knee_l, p.knee_r]
}

fn widest(a: &[[f32; 6]], b: &[[f32; 6]]) -> Result<f32, String> {
    if a.len() != b.len() {
        let (a, b) = (a.len(), b.len());
        return Err(format!("walks differ in length: {a} vs {b}"));
    }
    let mut width = 0.0_f32;
    for (step, (a, b)) in a.iter().zip(b).enumerate() {
        for (x, y) in a.iter().zip(b) {
            if !(x.is_finite() && y.is_finite()) {
                return Err(format!("step {step}: {x} or {y} is not finite"));
            }
            width = width.max((x - y).abs());
        }
    }
    Ok(width)
}

fn fixture() -> Checked<(Figure, usize, f32)> {
    let own = walk_fixture::read()?;
    let figure = super::fixture(&own.figure)?;
    Ok((figure, own.steps, own.ik_angle_tolerance))
}

fn stays_within_tolerance(heading: f32, spot: [f32; 2], steps: usize) -> Checked {
    let (figure, _, ik) = fixture()?;
    let walk = |ground: &dyn Ground, (spot, dt): ([f32; 2], f32)| -> Vec<[f32; 6]> {
        let walker = figure.walker([0.0, 0.0], heading);
        let stances = stances(walker, spot, ground, [dt].repeat(steps));
        stances.iter().map(ik_degrees).collect()
    };
    for (name, ground) in grounds() {
        let base = walk(ground, (spot, DT));
        let mut moved = false;
        for (i, inputs) in nudged(spot).enumerate() {
            let other = walk(ground, inputs);
            let width = widest(&base, &other).map_err(|e| format!("{name}, nudge {i}: {e}"))?;
            assert!(
                width <= ik,
                "{name}, nudge {i}: a degree moved {width}, over {ik}"
            );
            moved |= width > 0.0;
        }
        assert!(
            moved,
            "{name}: no 1-ulp nudge moved the legs; it checks nothing"
        );
    }
    Ok(())
}

#[test]
fn bug_63_ik_degrees_stay_within_tolerance_under_ulp_noise() -> Checked {
    let (_, steps, _) = fixture()?;
    stays_within_tolerance(0.0, SPOT, steps)
}

#[test]
fn bug_91_a_sharp_turn_stays_within_tolerance_under_ulp_noise() -> Checked {
    stays_within_tolerance(TURN_FROM, TURN_TO, 120)
}

#[test]
fn bug_63_ik_angle_tolerance_stays_a_few_millidegrees() -> Checked {
    let (_, _, ik) = fixture()?;
    assert!(
        ik > 0.0 && ik <= 5e-3,
        "{ik} is not in MATH.md's 5e-3 degrees"
    );
    Ok(())
}

#[test]
fn bug_63_widest_refuses_a_non_finite_ik_degree() {
    let fine = [[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]];
    assert_eq!(widest(&fine, &fine), Ok(0.0));
    let nan = [[1.0, 2.0, 3.0, 4.0, f32::NAN, 6.0]];
    let far = [[f32::INFINITY, 2.0, 3.0, 4.0, 5.0, 6.0]];
    for bad in [nan, far] {
        assert!(widest(&fine, &bad).is_err() && widest(&bad, &fine).is_err());
    }
    assert!(widest(&fine, &[]).is_err());
}
