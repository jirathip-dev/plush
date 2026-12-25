mod cloaked;
mod coated;
mod farmer;
mod gown;
mod plate;

use plush_sewn::Outfit;

pub fn all() -> Vec<(&'static str, Outfit)> {
    vec![
        ("gown", gown::outfit()),
        ("plate", plate::outfit()),
        ("cloaked", cloaked::outfit()),
        ("coated", coated::outfit()),
        ("farmer", farmer::outfit()),
    ]
}
