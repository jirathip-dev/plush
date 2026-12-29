use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

const LEAST: &str = "1e-45";
const MOST: &str = "3.4028235e38";

type Size = Option<(i64, Vec<u8>)>;

fn long(digits: usize) -> i64 {
    i64::try_from(digits).unwrap_or(i64::MAX)
}

fn decimal(told: &str) -> (bool, Size) {
    let (minus, told) = match told.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, told),
    };
    let (digits, power) = told.split_once(['e', 'E']).unwrap_or((told, "0"));
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let digits = [whole, part].concat();
    let kept = digits.trim_start_matches('0');
    let zeros = digits.len() - kept.len();
    let kept = kept.trim_end_matches('0');
    if kept.is_empty() {
        return (false, None);
    }
    let furthest = if power.starts_with('-') {
        i64::MIN
    } else {
        i64::MAX
    };
    let power = power.parse().unwrap_or(furthest);
    let first = power.saturating_add(long(whole.len()) - long(zeros));
    (minus, Some((first, kept.into())))
}

fn within<E: Error>(told: &RawValue, signed: bool, ends: [&str; 2]) -> Result<f32, E> {
    let told = told.get();
    let own = told.parse();
    let own = own.map_err(|_| E::custom("something else where a number belongs"))?;
    let (minus, size) = decimal(told);
    let [least, most] = ends.map(|end| decimal(end).1);
    let kept = (signed || !minus) && (least..=most).contains(&size);
    Ok(if kept { own } else { f32::NAN })
}

fn one<'de, D: Deserializer<'de>>(from: D, ends: [&str; 2]) -> Result<f32, D::Error> {
    within(&Box::<RawValue>::deserialize(from)?, false, ends)
}

pub(super) fn size<'de, D: Deserializer<'de>>(from: D) -> Result<f32, D::Error> {
    one(from, [LEAST, MOST])
}

pub(super) fn radius<'de, D: Deserializer<'de>>(from: D) -> Result<f32, D::Error> {
    one(from, ["0", MOST])
}

pub(super) fn share<'de, D: Deserializer<'de>>(from: D) -> Result<f32, D::Error> {
    one(from, ["0", "1"])
}

pub(super) fn metres<'de, D: Deserializer<'de>>(from: D) -> Result<[f32; 3], D::Error> {
    let [x, y, z] = <[Box<RawValue>; 3]>::deserialize(from)?;
    let own = |told: &RawValue| within(told, true, ["0", MOST]);
    Ok([own(&x)?, own(&y)?, own(&z)?])
}
