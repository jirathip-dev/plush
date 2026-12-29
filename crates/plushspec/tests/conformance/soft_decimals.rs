use super::soft_doors::{taken, with};
use plushspec::{PlushSpecError, SoftMotion};
use std::error::Error;

type Checked = Result<(), Box<dyn Error>>;

const ONE: &str = "/frames/1/marks/0/pressed";
const RADIUS: &str = "/frames/1/marks/0/radius";
const BY: &str = "/frames/1/moved/0/by/1";
const AT: &str = "/frames/1/marks/0/at/2";

fn judged(all: &[(&str, &str, bool)]) -> Checked {
    for (at, told, wanted) in all {
        let text = with(at, told)?;
        assert_eq!(taken(&text)?, *wanted, "{at}: {told}");
        let got = SoftMotion::from_json_str(&text);
        let named = matches!(got, Err(PlushSpecError::MotionNotSound { .. }));
        assert_eq!(named, !wanted, "{at}: {told}: {got:?}");
    }
    Ok(())
}

#[test]
fn a_share_is_judged_as_written_beyond_what_64_bits_can_tell() -> Checked {
    let zeros = "0".repeat(400);
    let nines = format!("0.{}", "9".repeat(400));
    let over = format!("1.{zeros}1");
    let small = format!("0.{zeros}1");
    let large = format!("1{zeros}e-400");
    let larger = format!("1{zeros}1e-401");
    let less = format!("-{small}");
    let none = format!("-0.{zeros}e99999999999999999999");
    judged(&[
        (ONE, "1.00000000000000001", false),
        (ONE, "-1e-400", false),
        (ONE, "-1E-400", false),
        (ONE, "-1e-99999999999999999999", false),
        (ONE, less.as_str(), false),
        (ONE, over.as_str(), false),
        (ONE, "10.0000000000000000001e-1", false),
        (ONE, larger.as_str(), false),
        (ONE, "1e400", false),
        (ONE, "1e99999999999999999999", false),
        (ONE, "1e-400", true),
        (ONE, "1e-99999999999999999999", true),
        (ONE, small.as_str(), true),
        (ONE, nines.as_str(), true),
        (ONE, large.as_str(), true),
        (ONE, "0.0010E+3", true),
        (ONE, "100e-2", true),
        (ONE, "-0e5", true),
        (ONE, none.as_str(), true),
        ("/frames/1/marks/1/wet", "1.00000000000000001", false),
        ("/frames/1/marks/1/wet", "-1e-400", false),
    ])
}

#[test]
fn a_length_is_judged_as_written_beyond_what_64_bits_can_tell() -> Checked {
    let most = "3.4028235000000000000000e38";
    let past = "3.40282350000000000000001e38";
    let (minus, minus_past) = (format!("-{most}"), format!("-{past}"));
    judged(&[
        (RADIUS, "-1e-400", false),
        (RADIUS, "1e-400", true),
        (RADIUS, past, false),
        (RADIUS, most, true),
        (RADIUS, "1e400", false),
        ("/seconds", "0.99999999999999999999e-45", false),
        ("/seconds", "1.00000000000000000000e-45", true),
        ("/grain", "1e-400", false),
        ("/grain", "9999999999999999999999e-67", false),
        ("/grain", "10000000000000000000001e-67", true),
        ("/grain", past, false),
        ("/grain", "1e99999999999999999999", false),
        (BY, past, false),
        (BY, minus_past.as_str(), false),
        (BY, minus.as_str(), true),
        (BY, "-1e-400", true),
        (AT, past, false),
        (AT, minus_past.as_str(), false),
        (AT, "-1e400", false),
        (AT, most, true),
    ])
}

#[test]
fn a_number_becomes_the_nearest_of_32_bits_at_once() -> Checked {
    let between = 1.0 + f64::from(f32::EPSILON) / 2.0;
    let text = with(BY, &format!("{between}0000000000000000001"))?;
    let own = SoftMotion::from_json_str(&text)?;
    let by = own.frames.get(1).and_then(|frame| frame.moved.first());
    let by = by.map(|own| own.by[1]);
    assert_eq!(by, Some(1.0_f32.next_up()));
    Ok(())
}

#[test]
fn what_is_no_number_is_refused_where_one_belongs() -> Checked {
    for at in [ONE, RADIUS, BY, AT, "/seconds", "/grain"] {
        for told in ["null", "true", "\"0.5\"", "\"1\"", "[0.5]", "{}", "\"NaN\""] {
            let text = with(at, told)?;
            assert!(!taken(&text)?, "{at}: {told}");
            let got = SoftMotion::from_json_str(&text);
            assert!(matches!(got, Err(PlushSpecError::Json(_))), "{at}: {told}");
        }
    }
    for told in ["[0, 0]", "[0, 0, 0, 0]", "[]", "0"] {
        assert!(!taken(&with("/frames/1/moved/0/by", told)?)?, "{told}");
    }
    Ok(())
}
