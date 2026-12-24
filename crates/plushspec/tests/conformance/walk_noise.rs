use super::spec_root;
use super::walk_grounds::{DT, SPOT, TURN_FROM, TURN_TO, grounds};
use plushspec::walk::{Feet, Ground, Stance, Walk, Walker};
use plushspec::{Plush, PlushRigPose};
use std::error::Error;
use std::fs;

struct Inputs {
    heading: f32,
    spot: [f32; 2],
    dt: f32,
}

fn ulp(x: f32, away: bool) -> f32 {
    let bits = x.to_bits();
    f32::from_bits(if away { bits + 1 } else { bits - 1 })
}

fn nudged(heading: f32, spot: [f32; 2]) -> Vec<Inputs> {
    let mut out = Vec::new();
    for away in [false, true] {
        out.push(Inputs {
            heading,
            spot: [ulp(spot[0], away), spot[1]],
            dt: DT,
        });
        out.push(Inputs {
            heading,
            spot: [spot[0], ulp(spot[1], away)],
            dt: DT,
        });
        out.push(Inputs {
            heading,
            spot,
            dt: ulp(DT, away),
        });
    }
    out
}

fn walk(plush: &Plush, ground: &dyn Ground, steps: usize, inputs: &Inputs) -> Vec<Stance> {
    let pose = PlushRigPose::default();
    let walk = Walk {
        towards: Some(inputs.spot),
        pose: &pose,
        feet: Feet::Placed,
    };
    let mut walker = Walker::new(plush, [0.0, 0.0], inputs.heading);
    (0..steps)
        .map(|_| walker.step(inputs.dt, &walk, ground))
        .collect()
}

fn ik_degrees(stance: &Stance) -> [f32; 6] {
    let p = &stance.pose;
    [
        p.leg_l[0], p.leg_l[1], p.leg_r[0], p.leg_r[1], p.knee_l, p.knee_r,
    ]
}

fn widest(a: &[[f32; 6]], b: &[[f32; 6]]) -> Result<f32, String> {
    if a.len() != b.len() {
        return Err(format!(
            "walks differ in length: {} vs {}",
            a.len(),
            b.len()
        ));
    }
    let mut width = 0.0_f32;
    for (step, (a, b)) in a.iter().zip(b).enumerate() {
        for (x, y) in a.iter().zip(b) {
            if !(x.is_finite() && y.is_finite()) {
                return Err(format!(
                    "step {step}: an IK degree is not finite ({x} vs {y})"
                ));
            }
            width = width.max((x - y).abs());
        }
    }
    Ok(width)
}

fn degrees(stances: &[Stance]) -> Vec<[f32; 6]> {
    stances.iter().map(ik_degrees).collect()
}

fn fixture() -> Result<(Plush, usize, f32), Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/walk-conformance-v2.json"))?;
    let fixture: serde_json::Value = serde_json::from_str(&raw)?;
    let field = |key: &str| fixture.get(key).ok_or(format!("fixture has no {key}"));
    let plush_file: String = serde_json::from_value(field("plush")?.clone())?;
    let steps: usize = serde_json::from_value(field("steps")?.clone())?;
    let ik: f32 = serde_json::from_value(field("ik_angle_tolerance")?.clone())?;
    let plush = Plush::read(&fs::read_to_string(
        spec_root().join("fixtures").join(plush_file),
    )?)?;
    Ok((plush, steps, ik))
}

fn stays_within_tolerance(
    heading: f32,
    spot: [f32; 2],
    steps: usize,
) -> Result<(), Box<dyn Error>> {
    let (plush, _, ik) = fixture()?;
    let exact = Inputs {
        heading,
        spot,
        dt: DT,
    };
    for (name, ground) in grounds() {
        let base = degrees(&walk(&plush, ground, steps, &exact));
        let mut moved = false;
        for (i, inputs) in nudged(heading, spot).iter().enumerate() {
            let other = degrees(&walk(&plush, ground, steps, inputs));
            let width = widest(&base, &other).map_err(|e| format!("{name}, nudge {i}: {e}"))?;
            assert!(
                width <= ik,
                "{name}, nudge {i}: an IK degree moved {width} > ik_angle_tolerance {ik}"
            );
            moved |= width > 0.0;
        }
        assert!(
            moved,
            "{name}: no 1-ulp nudge moved the legs; the test checks nothing"
        );
    }
    Ok(())
}

#[test]
fn bug_63_ik_degrees_stay_within_tolerance_under_ulp_noise() -> Result<(), Box<dyn Error>> {
    let (_, steps, _) = fixture()?;
    stays_within_tolerance(0.0, SPOT, steps)
}

#[test]
fn bug_91_a_sharp_turn_stays_within_tolerance_under_ulp_noise() -> Result<(), Box<dyn Error>> {
    stays_within_tolerance(TURN_FROM, TURN_TO, 120)
}

#[test]
fn bug_63_ik_angle_tolerance_stays_a_few_millidegrees() -> Result<(), Box<dyn Error>> {
    let (_, _, ik) = fixture()?;
    assert!(
        ik > 0.0 && ik <= 5e-3,
        "ik_angle_tolerance {ik} must stay positive and no looser than the 5e-3 degrees MATH.md documents"
    );
    Ok(())
}

#[test]
fn bug_63_widest_refuses_a_non_finite_ik_degree() {
    let fine = [[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]];
    let mut bad = fine;
    if let Some(d) = bad.first_mut().and_then(|s| s.get_mut(4)) {
        *d = f32::NAN;
    }
    assert_eq!(widest(&fine, &fine), Ok(0.0));
    assert!(widest(&fine, &bad).is_err());
    assert!(widest(&bad, &fine).is_err());
    let mut far = fine;
    if let Some(d) = far.first_mut().and_then(|s| s.get_mut(0)) {
        *d = f32::INFINITY;
    }
    assert!(widest(&fine, &far).is_err());
    assert!(widest(&fine, &[]).is_err());
}
