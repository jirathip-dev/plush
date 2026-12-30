use super::schemas::{json, validate};
use super::soft::MOTION;
use super::{Checked, edited, raw};
use plushspec::{SoftMotion, SoftPlace};
use serde_json::{Value, json};

fn taken(at: &str, value: Value) -> Checked<[bool; 2]> {
    let doc = edited(MOTION, &[(at, value)])?;
    let schema = json("schemas/motion.schema.json")?;
    let read = SoftMotion::from_json_str(&doc.to_string());
    Ok([validate(&schema, &doc).is_ok(), read.is_ok()])
}

#[test]
fn schema_and_reader_end_the_grid_at_the_same_steps() -> Checked {
    let (low, high) = (i64::from(i32::MIN), i64::from(i32::MAX));
    for axis in 0..3 {
        let at = format!("/frames/1/moved/0/on/{axis}");
        for (step, fits) in [
            (low, true),
            (high, true),
            (low - 1, false),
            (high + 1, false),
            (i64::MIN, false),
            (i64::MAX, false),
        ] {
            assert_eq!(taken(&at, json!(step))?, [fits; 2], "{at}: {step}");
        }
        assert_eq!(taken(&at, json!(u64::MAX))?, [false; 2], "{at}");
        assert_eq!(taken(&at, json!(0.5))?, [false; 2], "{at}");
    }
    Ok(())
}

#[test]
fn the_furthest_numbers_are_written_as_the_schema_and_the_reader_take_them() -> Checked {
    let mut own = SoftMotion::from_json_str(&raw(MOTION)?)?;
    (own.seconds, own.grain) = (f32::MAX, f32::from_bits(1));
    let place = |on, by| SoftPlace { on, by };
    for frame in &mut own.frames {
        let ends = [[i32::MIN; 3], [i32::MAX; 3]];
        let ends = ends.into_iter().zip([[f32::MIN; 3], [f32::MAX; 3]]);
        frame.moved.extend(ends.map(|(on, by)| place(on, by)));
    }
    for mark in own.frames.iter_mut().flat_map(|frame| &mut frame.marks) {
        (mark.at, mark.radius) = ([f32::MIN, f32::MAX, -0.0], f32::MAX);
        (mark.pressed, mark.wet) = (0.0, 1.0);
    }
    let text = own.to_json()?;
    validate(
        &json("schemas/motion.schema.json")?,
        &serde_json::from_str(&text)?,
    )?;
    assert_eq!(SoftMotion::from_json_str(&text)?, own);
    Ok(())
}
