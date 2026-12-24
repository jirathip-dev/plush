use super::{assert_abs_close, assert_close, spec_root};
use plushspec::walk::Stance;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;

#[derive(Deserialize)]
pub(super) struct WalkFixture {
    pub(super) schema_version: u32,
    pub(super) tolerance: f32,
    pub(super) ik_angle_tolerance: f32,
    pub(super) plush: String,
    pub(super) dt: f32,
    pub(super) towards: [f32; 2],
    pub(super) steps: usize,
    pub(super) every: usize,
    pub(super) grounds: BTreeMap<String, String>,
    pub(super) walks: BTreeMap<String, Vec<Recorded>>,
    pub(super) turn: Turn,
}

#[derive(Deserialize)]
pub(super) struct Turn {
    pub(super) heading: f32,
    pub(super) towards: [f32; 2],
    pub(super) steps: usize,
    pub(super) walks: BTreeMap<String, Vec<Recorded>>,
}

#[derive(Deserialize)]
pub(super) struct Recorded {
    pub(super) step: usize,
    pub(super) origin: [f32; 3],
    pub(super) rotation: [[f32; 3]; 3],
    pub(super) pose: serde_json::Value,
    pub(super) ears: f32,
    pub(super) speed: f32,
    pub(super) arrived: bool,
}

#[derive(Clone, Copy)]
enum Tol {
    Scaled(f32),
    Fixed(f32),
}

fn close(got: &serde_json::Value, want: &serde_json::Value, tol: Tol, ik: f32, at: &str) {
    match (got, want) {
        (serde_json::Value::Object(g), serde_json::Value::Object(w)) => {
            assert_eq!(g.len(), w.len(), "{at}");
            for (key, w) in w {
                let field_tol = if matches!(key.as_str(), "legL" | "legR" | "kneeL" | "kneeR") {
                    Tol::Fixed(ik)
                } else {
                    tol
                };
                close(&g[key], w, field_tol, ik, &format!("{at}.{key}"));
            }
        }
        (serde_json::Value::Array(g), serde_json::Value::Array(w)) => {
            assert_eq!(g.len(), w.len(), "{at}");
            for (g, w) in g.iter().zip(w) {
                close(g, w, tol, ik, at);
            }
        }
        (serde_json::Value::Number(_), serde_json::Value::Number(_)) => {
            let number = |v: &serde_json::Value| serde_json::from_value::<f32>(v.clone()).ok();
            match (number(got), number(want), tol) {
                (Some(g), Some(w), Tol::Scaled(t)) => assert_close(g, w, t, at),
                (Some(g), Some(w), Tol::Fixed(t)) => assert_abs_close(g, w, t, at),
                _ => assert_eq!(got, want, "{at}"),
            }
        }
        _ => assert_eq!(got, want, "{at}"),
    }
}

pub(super) fn read() -> Result<WalkFixture, Box<dyn Error>> {
    let raw = fs::read_to_string(spec_root().join("fixtures/walk-conformance-v2.json"))?;
    Ok(serde_json::from_str(&raw)?)
}

impl WalkFixture {
    pub(super) fn assert_matches(
        &self,
        name: &str,
        stances: &[Stance],
        want: &[Recorded],
    ) -> Result<(), Box<dyn Error>> {
        let (tol, ik) = (self.tolerance, self.ik_angle_tolerance);
        assert_eq!(stances.len() / self.every, want.len(), "{name}");
        for w in want {
            let at = format!("{name} step {}", w.step);
            assert_eq!(w.step % self.every, 0, "{at}");
            let stance = stances.get(w.step - 1).ok_or("step")?;
            let place = &stance.place.world;
            for (g, w) in place.origin.iter().zip(w.origin) {
                assert_close(*g, w, tol, &at);
            }
            let turned = place.rotation.iter().flatten();
            for (g, w) in turned.zip(w.rotation.iter().flatten()) {
                assert_close(*g, *w, tol, &at);
            }
            let pose = serde_json::to_value(&stance.pose)?;
            close(&pose, &w.pose, Tol::Scaled(tol), ik, &at);
            assert_close(stance.ears, w.ears, tol, &at);
            assert_close(stance.speed, w.speed, tol, &at);
            assert_eq!(stance.arrived, w.arrived, "{at}");
        }
        Ok(())
    }
}

#[test]
#[should_panic(expected = "pose.kneeR")]
fn ik_angle_tolerance_does_not_scale_with_large_angles() {
    let want = serde_json::json!({ "kneeR": 123.7_f32, "legL": [-100.7_f32, 0.0_f32] });
    let within = serde_json::json!({ "kneeR": 123.704_f32, "legL": [-100.704_f32, 0.004_f32] });
    close(&within, &want, Tol::Scaled(1e-5), 0.005, "within");
    let over = serde_json::json!({ "kneeR": 123.71_f32, "legL": [-100.7_f32, 0.0_f32] });
    close(&over, &want, Tol::Scaled(1e-5), 0.005, "pose");
}

#[test]
#[should_panic(expected = "pose.legL")]
fn ik_array_tolerance_does_not_scale_with_large_angles() {
    let want = serde_json::json!({ "legL": [-100.7_f32, 0.0_f32] });
    let got = serde_json::json!({ "legL": [-100.71_f32, 0.0_f32] });
    close(&got, &want, Tol::Scaled(1e-5), 0.005, "pose");
}
