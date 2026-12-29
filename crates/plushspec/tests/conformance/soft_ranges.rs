use super::schemas::{json, validate};
use super::soft_doors::taken as by_every_way;
use plushspec::{PlushSpecError, SoftMotion};
use serde_json::Value;
use std::error::Error;

type Checked = Result<(), Box<dyn Error>>;

const SHARES: [&str; 2] = ["/frames/1/marks/0/pressed", "/frames/1/marks/1/wet"];
const SIZES: [&str; 2] = ["/seconds", "/grain"];
const RADIUS: &str = "/frames/1/marks/0/radius";
const WAYS: [&str; 6] = [
    "/frames/1/moved/0/by/0",
    "/frames/1/moved/0/by/1",
    "/frames/1/moved/0/by/2",
    "/frames/1/marks/0/at/0",
    "/frames/1/marks/0/at/1",
    "/frames/1/marks/0/at/2",
];

fn judged(at: &str, told: &str, taken: bool) -> Checked {
    let mut doc = json("fixtures/neutral-press.motion.json")?;
    *doc.pointer_mut(at).ok_or(at)? = "here".into();
    let text = doc.to_string().replacen("\"here\"", told, 1);
    let doc: Value = serde_json::from_str(&text)?;
    let schema = json("schemas/motion.schema.json")?;
    let by_schema = validate(&schema, &doc).is_ok();
    assert_eq!(by_schema, taken, "the schema, {at}: {told}");
    assert_eq!(by_every_way(&text)?, taken, "{at}: {told}");
    let read = SoftMotion::from_json_str(&text);
    let as_wanted = match &read {
        Ok(_) => taken,
        Err(PlushSpecError::MotionNotSound { .. }) => !taken,
        Err(_) => false,
    };
    assert!(as_wanted, "the reader, {at}: {told}: {read:?}");
    Ok(())
}

fn all(at: &[&str], told: &[&str], taken: bool) -> Checked {
    for at in at {
        for told in told {
            judged(at, told, taken)?;
        }
    }
    Ok(())
}

const LAST: [&str; 5] = [
    "3.4028235e38",
    "3.4028234663852886e38",
    "3.40282349e38",
    "340282350000000000000000000000000000000",
    "340282346638528859811704183484516925440",
];
const PAST: [&str; 4] = [
    "3.40282351e38",
    "3.4028235000001e38",
    "3.40282356e38",
    "340282351000000000000000000000000000000",
];

#[test]
fn a_share_just_past_its_ends_is_refused() -> Checked {
    all(&SHARES, &["0", "-0.0", "1", "1.0", "1e0", "1e-50"], true)?;
    all(&SHARES, &["0.9999999999", "1e-300"], true)?;
    let past = ["1.00000001", "1.0000000000001", "1.00000006", "2"];
    all(&SHARES, &past, false)?;
    all(&SHARES, &["-1e-46", "-1e-300", "-1e-45", "-1"], false)
}

#[test]
fn a_radius_just_past_its_ends_is_refused() -> Checked {
    all(&[RADIUS], &["0", "-0.0", "1e-46", "1e-300"], true)?;
    all(&[RADIUS], &LAST, true)?;
    all(&[RADIUS], &["-1e-46", "-1e-300", "-1e-45"], false)?;
    all(&[RADIUS], &PAST, false)
}

#[test]
fn seconds_and_grain_just_past_their_ends_are_refused() -> Checked {
    all(&SIZES, &["1e-45", "1.4e-45", "1.1e-45"], true)?;
    all(&SIZES, &LAST, true)?;
    let under = ["8e-46", "9.99999e-46", "7e-46", "1e-300", "0", "-1e-46"];
    all(&SIZES, &under, false)?;
    all(&SIZES, &PAST, false)
}

#[test]
fn a_place_or_a_way_just_past_its_ends_is_refused() -> Checked {
    all(&WAYS, &["0", "-0.0", "1e-300", "-1e-300"], true)?;
    for (told, taken) in [(&LAST[..], true), (&PAST[..], false)] {
        all(&WAYS, told, taken)?;
        for told in told {
            all(&WAYS, &[&format!("-{told}")], taken)?;
        }
    }
    Ok(())
}
