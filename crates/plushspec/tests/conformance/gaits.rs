use super::{Checked, assert_close, fixture};
use plushspec::{GaitPose, PlushGait, sample_gait};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Fixture {
    schema_version: u32,
    tolerance: f32,
    gait: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    gait: PlushGait,
    phase: f32,
    speed: f32,
    expected: BTreeMap<String, f32>,
}

fn assert_gait(p: &GaitPose, expected: &BTreeMap<String, f32>, tol: f32, at: &str) -> Checked {
    let got = [
        ("foot_l_z", p.foot_l_z),
        ("foot_r_z", p.foot_r_z),
        ("foot_l_y", p.foot_l_y),
        ("foot_r_y", p.foot_r_y),
        ("pelvis_y_offset", p.pelvis_y_offset),
        ("torso_roll", p.torso_roll),
        ("arm_l_swing", p.arm_l_swing),
        ("arm_r_swing", p.arm_r_swing),
        ("ear_bounce", p.ear_bounce),
        ("tail_yaw", p.tail_yaw),
    ];
    assert_eq!(got.len(), expected.len(), "{at}");
    for (name, g) in got {
        let want = expected.get(name).ok_or(name)?;
        assert_close(g, *want, tol, &format!("{at}: {name}"));
    }
    Ok(())
}

#[test]
fn gait_conformance() -> Checked {
    let fixture: Fixture = fixture("gait-conformance-v1.json")?;
    assert_eq!(fixture.schema_version, 1);
    assert!(fixture.tolerance <= 1e-5);
    for c in &fixture.gait {
        let pose = sample_gait(&c.gait, c.phase, c.speed);
        assert_gait(&pose, &c.expected, fixture.tolerance, &c.name)?;
    }
    Ok(())
}
