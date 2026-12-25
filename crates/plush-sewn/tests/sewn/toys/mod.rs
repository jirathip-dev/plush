mod knitted;
mod person;
mod robot;
mod shaggy;
mod spiny;
mod velvet;
mod wide;
mod winged;

use plush_sewn::Pattern;

pub fn all() -> Vec<(&'static str, Pattern)> {
    vec![
        ("shaggy", shaggy::pattern()),
        ("velvet", velvet::pattern()),
        ("knitted", knitted::pattern()),
        ("wide", wide::pattern()),
        ("winged", winged::pattern()),
        ("spiny", spiny::pattern()),
        ("person", person::pattern()),
        ("robot", robot::pattern()),
    ]
}
