use super::soft::MOTION;
use super::{Checked, edited, tree};
use plushspec::{SoftFrame, SoftLate, SoftMark, SoftMotion, SoftPlace};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt::Debug;

pub fn with(at: &str, told: &str) -> Checked<String> {
    let doc = edited(MOTION, &[(at, "here".into())])?;
    Ok(doc.to_string().replacen("\"here\"", told, 1))
}

fn by_serde<T: DeserializeOwned>(text: &str) -> [serde_json::Result<T>; 3] {
    [
        serde_json::from_str(text),
        serde_json::from_slice(text.as_bytes()),
        serde_json::from_reader(text.as_bytes()),
    ]
}

/// Whether every way into a motion takes `text`, which all must judge alike.
pub fn taken(text: &str) -> Result<bool, String> {
    let own = SoftMotion::from_json_str(text);
    for other in by_serde::<SoftMotion>(text) {
        match (&own, other) {
            (Ok(own), Ok(other)) if *own == other => {}
            (Err(_), Err(_)) => {}
            (own, other) => return Err(format!("{text}: {own:?}, but {other:?}")),
        }
    }
    Ok(own.is_ok())
}

const ONE: &str = "/frames/1/marks/0/pressed";
const RADIUS: &str = "/frames/1/marks/0/radius";
const BY: &str = "/frames/1/moved/0/by/1";
const AT: &str = "/frames/1/marks/0/at/2";

#[test]
fn every_way_in_refuses_the_same_files() -> Checked {
    assert!(taken(&tree(MOTION)?.to_string())?);
    let twice = json!([{ "on": [1, 2, 3], "by": [0, 0, 1] }, { "on": [1, 2, 3], "by": [0, 1, 0] }]);
    for (at, value, why) in [
        ("/schema_version", json!(0), "schema version: 0"),
        ("/schema_version", json!(2), "schema version: 2"),
        ("/seconds", json!(0), "seconds and grain"),
        ("/grain", json!(-0.1), "seconds and grain"),
        ("/grain", json!(1e39), "seconds and grain"),
        ("/frames/2/moved", twice, "frame 2, moved: one place twice"),
        (BY, json!(1e39), "frame 1, moved: not"),
        (
            "/frames/0/late",
            json!({ "tail": [0, 0, 0, 0] }),
            "frame 0, late",
        ),
        ("/frames/1/late/tail/3", json!(1.1), "frame 1, late"),
        (ONE, json!(1.000_000_01), "frame 1, marks"),
        (RADIUS, json!(-1), "frame 1, marks"),
        (AT, json!(-1e39), "frame 1, marks"),
    ] {
        let mut doc = tree(MOTION)?;
        let own = match at {
            "/frames/2/moved" | "/frames/0/late" => {
                let (frame, key) = at.rsplit_once('/').ok_or(at)?;
                let frame = doc.pointer_mut(frame).and_then(Value::as_object_mut);
                frame.ok_or(at)?.entry(key).or_insert(Value::Null)
            }
            _ => doc.pointer_mut(at).ok_or(at)?,
        };
        *own = value;
        let text = doc.to_string();
        assert!(!taken(&text)?, "{at}");
        let first = SoftMotion::from_json_str(&text).map_err(|e| e.to_string());
        let by_value = serde_json::from_value::<SoftMotion>(doc);
        let others = by_serde::<SoftMotion>(&text).into_iter().chain([by_value]);
        let others = others.map(|own| own.map_err(|e| e.to_string()));
        for own in others.chain([first]) {
            let told = own.err().ok_or(at)?;
            assert!(told.contains(why), "{at}: {told}");
        }
    }
    Ok(())
}

fn alone<T: DeserializeOwned + Debug>(text: &str, wanted: bool) {
    for own in by_serde::<T>(text) {
        assert_eq!(own.is_ok(), wanted, "{text}: {own:?}");
    }
}

#[test]
fn a_part_of_a_motion_is_judged_when_it_is_read_alone() {
    let still = "[0, 0, 0, 1]";
    for (pressed, wanted) in [
        ("1", true),
        ("1.00000001", false),
        ("1.00000000000000001", false),
        ("-1e-400", false),
    ] {
        let mark = format!("{{\"at\": [0, 0, 0], \"radius\": 1, \"pressed\": {pressed}}}");
        alone::<SoftMark>(&mark, wanted);
        alone::<SoftFrame>(&format!("{{\"marks\": [{mark}]}}"), wanted);
    }
    for (by, wanted) in [("-1e38", true), ("1e39", false), ("1e400", false)] {
        let place = format!("{{\"on\": [0, 0, 0], \"by\": [0, {by}, 0]}}");
        alone::<SoftPlace>(&place, wanted);
        alone::<SoftFrame>(&format!("{{\"moved\": [{place}]}}"), wanted);
        alone::<SoftFrame>(&format!("{{\"moved\": [{place}, {place}]}}"), false);
    }
    for (turn, wanted) in [
        (still, true),
        ("[0, 0, 0, 0]", false),
        ("[1, 1, 0, 0]", false),
    ] {
        for part in ["ear_l", "ear_r", "tail"] {
            let late = format!("{{\"{part}\": {turn}}}");
            alone::<SoftLate>(&late, wanted);
            alone::<SoftFrame>(&format!("{{\"late\": {late}}}"), wanted);
        }
    }
    alone::<SoftLate>("{}", true);
    alone::<SoftFrame>("{}", true);
    alone::<SoftFrame>("[]", false);
    alone::<SoftPlace>("[[0, 0, 0], [0, 0, 0]]", false);
    alone::<SoftMark>("[[0, 0, 0], 1, 0, 0]", false);
    alone::<SoftLate>(&format!("[{still}, {still}, {still}]"), false);
}

fn unwritten<T: Serialize + Debug>(own: &T) {
    let got = serde_json::to_string(own);
    assert!(got.is_err(), "{own:?} is written as {got:?}");
}

#[test]
fn serde_writes_only_what_can_be_read() -> Checked {
    let own = SoftMotion::from_json_str(&tree(MOTION)?.to_string())?;
    let text = serde_json::to_string(&own)?;
    assert_eq!(text, own.to_json()?);
    assert_eq!(serde_json::from_str::<SoftMotion>(&text)?, own);
    let whole = |frame: SoftFrame| {
        unwritten(&frame);
        let frames = vec![frame];
        unwritten(&SoftMotion {
            frames,
            ..own.clone()
        });
    };
    let place = SoftPlace {
        on: [0; 3],
        by: [0.0, f32::NAN, 0.0],
    };
    unwritten(&place);
    let zero = SoftPlace {
        by: [0.0; 3],
        ..place
    };
    for moved in [vec![place], vec![zero, zero]] {
        whole(SoftFrame {
            moved,
            ..SoftFrame::default()
        });
    }
    let mark = SoftMark {
        at: [0.0; 3],
        radius: 1.0,
        pressed: 1.5,
        wet: 0.0,
    };
    unwritten(&mark);
    whole(SoftFrame {
        marks: vec![mark],
        ..SoftFrame::default()
    });
    let late = SoftLate {
        tail: [0.0; 4],
        ..SoftLate::default()
    };
    unwritten(&late);
    whole(SoftFrame {
        late,
        ..SoftFrame::default()
    });
    for (schema_version, grain) in [(2, 0.1), (1, 0.0), (1, f32::INFINITY)] {
        unwritten(&SoftMotion {
            schema_version,
            grain,
            ..own.clone()
        });
    }
    Ok(())
}

macro_rules! called_by_name {
    ($($own:ident $text:literal;)*) => {$(
        let mut from = serde_json::Deserializer::from_str($text);
        let read = $own::deserialize(&mut from);
        assert!(read.is_err(), "{}: {read:?}", $text);
    )*};
}

#[test]
fn a_part_whose_own_serde_calls_are_named_is_judged_too() {
    called_by_name! {
        SoftMotion r#"{"schema_version": 9, "id": "a", "seconds": 1, "grain": 1, "frames": []}"#;
        SoftFrame r#"{"late": {"tail": [0, 0, 0, 0]}}"#;
        SoftPlace "[[0, 0, 0], [0, 0, 0]]";
        SoftLate r#"{"tail": [0, 0, 0, 0]}"#;
        SoftMark r#"{"at": [0, 0, 0], "radius": -1}"#;
    }
    let late = SoftLate {
        tail: [0.0; 4],
        ..SoftLate::default()
    };
    let frame = SoftFrame {
        late,
        ..SoftFrame::default()
    };
    assert!(late.serialize(serde_json::value::Serializer).is_err());
    assert!(frame.serialize(serde_json::value::Serializer).is_err());
}
