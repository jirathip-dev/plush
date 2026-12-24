use super::legs::Legs;
use crate::rig::{PlushRigLie, PlushRigSpec};
use std::collections::BTreeMap;

fn any_v3() -> [f32; 3] {
    [any_length(), any_length(), any_length()]
}

fn any_length() -> f32 {
    let v: f32 = kani::any();
    kani::assume(v.abs() <= 1e6);
    v
}

fn any_legs() -> Legs {
    Legs::of(&PlushRigSpec {
        hips: [0.0; 3],
        head: [0.0; 3],
        shoulder: [0.0; 3],
        arm_root: [0.0; 3],
        hip_joint: any_v3(),
        knee: any_v3(),
        ankle: any_v3(),
        tail_root: [0.0; 3],
        upper_arm: 0.0,
        forearm: 0.0,
        tail: [[0.0; 4]; 4],
        lie: PlushRigLie {
            offset: [0.0; 3],
            roll: 0.0,
        },
        marks: BTreeMap::new(),
        bound: Vec::new(),
    })
}

fn squared(x: f32, power: i32) -> f32 {
    assert!(power == 2);
    x * x
}

#[kani::proof]
#[kani::unwind(2)]
#[kani::stub(f32::powi, squared)]
fn leg_drop_is_never_negative() {
    let drop = any_legs().drop(any_v3(), any_v3());
    assert!(drop.is_finite() && drop >= 0.0);
}
