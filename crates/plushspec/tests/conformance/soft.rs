use super::spec_root;
use plushspec::{
    MOTION_SCHEMA_VERSION, PlushSpecError, SoftField, SoftFrame, SoftLate, SoftMark, SoftMotion,
    SoftPlace,
};
use serde_json::{Value, json};
use std::error::Error;
use std::fs;

type Checked = Result<(), Box<dyn Error>>;

fn text() -> Result<String, Box<dyn Error>> {
    let path = spec_root().join("fixtures/neutral-press.motion.json");
    Ok(fs::read_to_string(path)?)
}

#[test]
fn a_saved_motion_reads_as_it_is_written_down() -> Checked {
    let own = SoftMotion::from_json_str(&text()?)?;
    assert_eq!(own.schema_version, MOTION_SCHEMA_VERSION);
    assert_eq!((own.id.as_str(), own.grain), ("neutral-press", 0.125));
    let [quiet, pressed, rising] = own.frames.as_slice() else {
        return Err("three frames".into());
    };
    assert!(quiet.is_still());
    assert_eq!(pressed.moved.len(), 3);
    assert_eq!(
        pressed.moved.first(),
        Some(&SoftPlace {
            on: [0, 4, 2],
            by: [0.0, 0.0, -0.04]
        })
    );
    assert!(!pressed.late.is_still() && !pressed.is_still());
    assert_eq!(pressed.late.tail, [0.0, 0.6, 0.0, 0.8]);
    assert_eq!(pressed.late.ear_l, SoftLate::default().ear_l);
    let dry = SoftMark {
        at: [0.0, 0.5, 0.25],
        radius: 0.125,
        pressed: 0.5,
        wet: 0.0,
    };
    assert_eq!(rising.marks, [dry]);
    assert!(rising.late.is_still() && !rising.is_still());
    assert_eq!(SoftMotion::from_json_str(&own.to_json()?)?, own);
    Ok(())
}

#[test]
fn only_this_version_is_read() -> Checked {
    for version in [0, 2, 9] {
        let mut newer: Value = serde_json::from_str(&text()?)?;
        *newer.pointer_mut("/schema_version").ok_or("version")? = version.into();
        let got = SoftMotion::from_json_str(&newer.to_string());
        assert!(
            matches!(got, Err(PlushSpecError::UnsupportedSchemaVersion(n)) if n == version),
            "{version}: {got:?}"
        );
    }
    Ok(())
}

fn with(at: &str, value: Value) -> Result<Result<SoftMotion, PlushSpecError>, Box<dyn Error>> {
    let mut own: Value = serde_json::from_str(&text()?)?;
    *own.pointer_mut(at).ok_or(at.to_string())? = value;
    Ok(SoftMotion::from_json_str(&own.to_string()))
}

#[test]
fn a_number_out_of_its_range_is_refused_by_name() -> Checked {
    let place = json!({ "on": [0, 4, 2], "by": [0.0, 0.0, 0.0] });
    for (at, value, why) in [
        ("/seconds", json!(0.0), "seconds and grain"),
        ("/seconds", json!(-1.0), "seconds and grain"),
        ("/grain", json!(0.0), "seconds and grain"),
        ("/grain", json!(1e39), "seconds and grain"),
        (
            "/frames/1/moved/1",
            place,
            "frame 1, moved: one place twice",
        ),
        ("/frames/1/moved/0/by/2", json!(1e39), "frame 1, moved: not"),
        ("/frames/1/late/tail/3", json!(0.9), "frame 1, late"),
        ("/frames/1/late/tail/3", json!(0.7), "frame 1, late"),
        ("/frames/1/marks/0/at/0", json!(-1e39), "frame 1, marks"),
        ("/frames/1/marks/0/radius", json!(-0.1), "frame 1, marks"),
        ("/frames/1/marks/0/radius", json!(1e39), "frame 1, marks"),
        ("/frames/1/marks/1/wet", json!(1.01), "frame 1, marks"),
        ("/frames/2/marks/0/pressed", json!(-0.01), "frame 2, marks"),
    ] {
        match with(at, value)? {
            Err(e @ PlushSpecError::MotionNotSound { .. }) => {
                let told = e.to_string();
                assert!(told.contains(why), "{at}: {told}");
                assert!(told.starts_with("a soft motion is not sound: "), "{told}");
            }
            other => return Err(format!("{at}: {other:?}").into()),
        }
    }
    let edge = with("/frames/2/marks/0/pressed", json!(1.0))?;
    assert!(edge.is_ok() && with("/frames/2/marks/0/radius", json!(0.0))?.is_ok());
    Ok(())
}

#[test]
fn an_unknown_key_is_refused_wherever_it_stands() -> Checked {
    for (at, value) in [
        ("/frames/0", json!({ "since": 1 })),
        ("/frames/1/late", json!({ "nose": [0.0, 0.0, 0.0, 1.0] })),
        (
            "/frames/1/marks/0",
            json!({ "at": [0, 0, 0], "radius": 1, "hot": 1 }),
        ),
        (
            "/frames/1/moved/0",
            json!({ "on": [0, 0, 0], "by": [0, 0, 0], "to": 1 }),
        ),
    ] {
        let got = with(at, value)?;
        assert!(matches!(got, Err(PlushSpecError::Json(_))), "{at}: {got:?}");
    }
    let more = text()?.replacen("\"id\"", "\"fps\": 24, \"id\"", 1);
    assert!(SoftMotion::from_json_str(&more).is_err());
    Ok(())
}

const DENT: SoftPlace = SoftPlace {
    on: [-1, 2, 0],
    by: [0.8, -1.6, 0.4],
};

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
}

#[test]
fn a_place_between_places_moves_by_an_even_mix_of_them() {
    let field = SoftField::new(0.5, &[DENT]);
    for (at, share) in [
        ([-0.5, 1.0, 0.0], 1.0),
        ([-0.25, 1.0, 0.0], 0.5),
        ([-0.75, 1.0, 0.0], 0.5),
        ([-0.5, 1.125, 0.0], 0.75),
        ([-0.5, 1.0, -0.375], 0.25),
        ([-0.25, 1.25, 0.25], 0.125),
        ([0.0, 1.0, 0.0], 0.0),
        ([0.5, 1.0, 0.0], 0.0),
        ([-1.25, 1.0, 0.0], 0.0),
    ] {
        let want = DENT.by.map(|x| x * share);
        assert!(near(field.at(at), want), "{at:?}: {:?}", field.at(at));
        assert_eq!(field.reaches(at), share > 0.0);
    }
    let two = SoftPlace {
        on: [0, 2, 0],
        by: [0.0, 1.6, 0.0],
    };
    let both = SoftField::new(0.5, &[DENT, two]);
    assert!(near(both.at([-0.25, 1.0, 0.0]), [0.4, 0.0, 0.2]));
}

#[test]
fn a_field_of_nothing_moves_nothing() {
    assert!(SoftField::default().is_still());
    assert!(SoftField::new(0.5, &SoftFrame::default().moved).is_still());
    assert!(!SoftField::new(0.5, &[DENT]).is_still());
    let unmoved = SoftPlace {
        by: [0.0, -0.0, 0.0],
        ..DENT
    };
    assert!(SoftField::new(0.5, &[unmoved]).is_still());
    for grain in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let field = SoftField::new(grain, &[DENT]);
        assert!(field.is_still());
        assert_eq!(field.at([0.0; 3]).map(f32::to_bits), [0; 3]);
        assert!(!field.reaches([0.0; 3]));
    }
    let far = SoftField::new(0.5, &[DENT]);
    assert_eq!(far.at([f32::MAX, f32::MIN, 1e20]), [0.0; 3]);
}

#[test]
fn a_motion_starts_empty_and_only_with_sound_steps() -> Checked {
    let own = SoftMotion::new("own", 0.5, 0.25)?;
    assert_eq!(
        (own.id.as_str(), own.seconds, own.grain),
        ("own", 0.5, 0.25)
    );
    assert_eq!(own.frames.len(), 0);
    assert_eq!(SoftMotion::from_json_str(&own.to_json()?)?, own);
    for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        for (seconds, grain) in [(bad, 0.25), (0.5, bad)] {
            let got = SoftMotion::new("own", seconds, grain);
            assert!(matches!(got, Err(PlushSpecError::MotionNotSound { .. })));
        }
    }
    Ok(())
}
