use std::path::PathBuf;

use plush_loom::standard_rig;
use plush_loom::{Activity, ArticulatedFrame, Expression, Idle, activity_pose, articulate};
use serde::{Deserialize, Serialize};

use crate::Result;
use crate::articulation::{ACTIVITIES, EXPRESSIONS, centre, frame, still};

const TOLERANCE: f32 = 1e-4;

#[derive(Serialize, Deserialize, PartialEq)]
struct Shot {
    name: String,
    parts: Vec<String>,
    values: Vec<f32>,
}

fn shot(name: String, frame: &ArticulatedFrame) -> Shot {
    let mut values = Vec::new();
    for part in &frame.parts {
        let axis = part.local.transform_vector3(loom_render::Vec3::X);
        values.extend(centre(part.local).to_array());
        values.extend(axis.to_array());
        values.extend(part.size.to_array());
    }
    for socket in [frame.carry_socket, frame.tool_socket, frame.hat_socket] {
        values.extend(centre(socket).to_array());
    }
    values.extend(frame.head_top.to_array());
    let parts = frame.parts.iter();
    let parts = parts
        .map(|p| format!("{:?} {:?}", p.slot, p.shape))
        .collect();
    Shot {
        name,
        parts,
        values,
    }
}

fn living(breath: f32, ear_bounce: f32) -> ArticulatedFrame {
    let pose = activity_pose(Activity::Walk, Expression::Alert, 1.3);
    let idle = Idle {
        breath,
        ..still(0.3)
    };
    articulate(&standard_rig(), &pose, Expression::Alert, idle, ear_bounce)
}

fn shots() -> Vec<Shot> {
    let mut shots = Vec::new();
    for activity in ACTIVITIES {
        let at = frame(activity, Expression::Neutral, 0.0);
        shots.push(shot(format!("{activity:?}"), &at));
    }
    for expression in EXPRESSIONS {
        for blink in [0.0, 1.0] {
            let at = frame(Activity::Idle, expression, blink);
            shots.push(shot(format!("{expression:?} blink {blink}"), &at));
        }
    }
    for (breath, ears) in [(0.8, 0.05), (-0.6, -0.03)] {
        shots.push(shot(
            format!("breath {breath} ears {ears}"),
            &living(breath, ears),
        ));
    }
    shots
}

fn path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/loom/articulation.json")
}

#[test]
fn every_activity_expression_and_breath_matches_the_reference() -> Result {
    let now = shots();
    if std::env::var_os("PLUSH_LOOM_BLESS").is_some() {
        std::fs::write(path(), serde_json::to_string(&now)?)?;
    }
    let saved: Vec<Shot> = serde_json::from_str(&std::fs::read_to_string(path())?)?;
    assert_eq!(saved.len(), now.len());
    for (was, is) in saved.iter().zip(&now) {
        assert_eq!((&was.name, &was.parts), (&is.name, &is.parts));
        assert_eq!(was.values.len(), is.values.len(), "{}", is.name);
        let off = was
            .values
            .iter()
            .zip(&is.values)
            .map(|(a, b)| (a - b).abs());
        let worst = off.fold(0.0_f32, f32::max);
        assert!(worst <= TOLERANCE, "{} moved by {worst}", is.name);
    }
    Ok(())
}
