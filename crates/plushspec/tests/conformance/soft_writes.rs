use super::schemas::{json, validate};
use plushspec::{PlushSpecError, SoftMark, SoftMotion, SoftPlace};
use serde_json::{Value, json};
use std::error::Error;

type Checked = Result<(), Box<dyn Error>>;

fn fixture() -> Result<SoftMotion, Box<dyn Error>> {
    let own = json("fixtures/neutral-press.motion.json")?;
    Ok(SoftMotion::from_json_str(&own.to_string())?)
}

fn refused(what: &str, why: &str, change: impl Fn(&mut SoftMotion)) -> Checked {
    let mut own = fixture()?;
    change(&mut own);
    match own.to_json() {
        Err(PlushSpecError::MotionNotSound { at }) if at.contains(why) => Ok(()),
        other => Err(format!("{what}: {other:?}").into()),
    }
}

const BAD: [f32; 3] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];

#[test]
fn no_number_that_is_none_is_written() -> Checked {
    for bad in BAD {
        refused("seconds", "seconds and grain", |own| own.seconds = bad)?;
        refused("grain", "seconds and grain", |own| own.grain = bad)?;
        for i in 0..3 {
            let put = |all: &mut [f32]| all.iter_mut().skip(i).take(1).for_each(|x| *x = bad);
            let moved = |own: &mut SoftMotion| {
                let all = own.frames.iter_mut().flat_map(|frame| &mut frame.moved);
                all.take(1).for_each(|place| put(&mut place.by));
            };
            refused("by", "frame 1, moved: not", moved)?;
            refused("at", "frame 1, marks", |own| {
                marks(own, |mark| put(&mut mark.at));
            })?;
            for part in 0..3 {
                refused("late", "frame 2, late", |own| {
                    let late = own.frames.iter_mut().skip(2).map(|frame| &mut frame.late);
                    for late in late {
                        let all = [&mut late.ear_l, &mut late.ear_r, &mut late.tail];
                        all.into_iter().skip(part).take(1).for_each(|x| put(x));
                    }
                })?;
            }
        }
        refused("radius", "frame 1, marks", |own| {
            marks(own, |mark| mark.radius = bad);
        })?;
        refused("pressed", "frame 1, marks", |own| {
            marks(own, |mark| mark.pressed = bad);
        })?;
        refused("wet", "frame 1, marks", |own| {
            marks(own, |mark| mark.wet = bad);
        })?;
    }
    Ok(())
}

fn marks(own: &mut SoftMotion, change: impl Fn(&mut SoftMark)) {
    let all = own.frames.iter_mut().flat_map(|frame| &mut frame.marks);
    all.for_each(change);
}

#[test]
fn nothing_out_of_its_range_is_written() -> Checked {
    for bad in [0.0, -0.1] {
        refused("seconds", "seconds and grain", |own| own.seconds = bad)?;
        refused("grain", "seconds and grain", |own| own.grain = bad)?;
    }
    refused("a place", "frame 1, moved: one place twice", |own| {
        for frame in &mut own.frames {
            let again = frame.moved.first().map(|own| SoftPlace {
                by: [0.0; 3],
                ..*own
            });
            frame.moved.extend(again);
        }
    })?;
    for turn in [[0.0; 4], [0.0, 0.0, 0.0, 1.1], [0.5, 0.5, 0.5, 0.4]] {
        refused("late", "frame 0, late", |own| {
            for frame in &mut own.frames {
                frame.late.ear_r = turn;
            }
        })?;
    }
    refused("radius", "frame 1, marks", |own| {
        marks(own, |mark| mark.radius = -0.1);
    })?;
    for bad in [-0.01, 1.0_f32.next_up()] {
        refused("pressed", "frame 1, marks", |own| {
            marks(own, |mark| mark.pressed = bad);
        })?;
        refused("wet", "frame 1, marks", |own| {
            marks(own, |mark| mark.wet = bad);
        })?;
    }
    Ok(())
}

#[test]
fn no_other_version_is_written() -> Checked {
    for version in [0, 2, u32::MAX] {
        let own = SoftMotion {
            schema_version: version,
            ..fixture()?
        };
        let got = own.to_json();
        assert!(
            matches!(got, Err(PlushSpecError::UnsupportedSchemaVersion(n)) if n == version),
            "{version}: {got:?}"
        );
    }
    Ok(())
}

fn taken(at: &str, value: Value) -> Result<[bool; 2], Box<dyn Error>> {
    let mut doc = json("fixtures/neutral-press.motion.json")?;
    *doc.pointer_mut(at).ok_or(at)? = value;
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
fn schema_and_reader_take_the_same_furthest_numbers() -> Checked {
    let most = f32::MAX;
    for at in [
        "/seconds",
        "/grain",
        "/frames/1/moved/0/by/2",
        "/frames/1/marks/0/at/0",
        "/frames/1/marks/0/radius",
    ] {
        assert_eq!(taken(at, json!(most))?, [true; 2], "{at}: {most}");
        assert_eq!(taken(at, json!(3.402_823_5e38))?, [true; 2], "{at}");
        for past in [3.402_824e38, 1e39, 1e300] {
            assert_eq!(taken(at, json!(past))?, [false; 2], "{at}: {past}");
        }
    }
    for at in ["/frames/1/moved/0/by/2", "/frames/1/marks/0/at/0"] {
        assert_eq!(taken(at, json!(-most))?, [true; 2], "{at}: {most}");
        assert_eq!(taken(at, json!(-1e39))?, [false; 2], "{at}");
    }
    for at in ["/seconds", "/grain"] {
        let least = f32::from_bits(1);
        assert_eq!(taken(at, json!(least))?, [true; 2], "{at}: {least}");
        for none in [0.0, 1e-46, -1e-45] {
            assert_eq!(taken(at, json!(none))?, [false; 2], "{at}: {none}");
        }
    }
    Ok(())
}

#[test]
fn the_furthest_numbers_are_written_as_the_schema_and_the_reader_take_them() -> Checked {
    let mut own = fixture()?;
    (own.seconds, own.grain) = (f32::MAX, f32::from_bits(1));
    let place = |on, by| SoftPlace { on, by };
    for frame in &mut own.frames {
        let ends = [[i32::MIN; 3], [i32::MAX; 3]];
        let ends = ends.into_iter().zip([[f32::MIN; 3], [f32::MAX; 3]]);
        frame.moved.extend(ends.map(|(on, by)| place(on, by)));
    }
    marks(&mut own, |mark| {
        (mark.at, mark.radius) = ([f32::MIN, f32::MAX, -0.0], f32::MAX);
        (mark.pressed, mark.wet) = (0.0, 1.0);
    });
    let text = own.to_json()?;
    validate(
        &json("schemas/motion.schema.json")?,
        &serde_json::from_str(&text)?,
    )?;
    assert_eq!(SoftMotion::from_json_str(&text)?, own);
    Ok(())
}
