use plush_loom::{Control, Face, Sides};

use super::acted::{Acted, CAST, only};
use super::controls::{BROWS, lies, stays};

fn acting(raise: f32, knit: f32) -> Face {
    Face {
        raise: Sides::both(raise),
        ..only(Control::Knit, Sides::both(knit))
    }
}
fn browed(name: &str, up: f32, long: f32) -> Option<Acted> {
    let toy = CAST.iter().find(|toy| toy.name == name)?;
    let mut pattern = toy.pattern.clone();
    if let Some(brow) = &mut pattern.face.brow {
        brow.at.y += up;
        brow.length *= long;
    }
    Some(Acted::of(toy.name, &pattern))
}

#[test]
fn a_brow_set_high_stays_on_the_cloth_however_raise_and_knit_are_set() {
    let set = [
        ("robot", 0.04, 1.0),
        ("robot", 0.05, 1.4),
        ("person", 0.02, 1.0),
        ("winged", 0.02, 1.0),
        ("shaggy", 0.05, 1.0),
    ];
    for (name, up, long) in set {
        let Some(toy) = browed(name, up, long) else {
            assert_eq!(name, "", "no such toy");
            continue;
        };
        stays(&toy, &BROWS, Face::default(), &format!("{up} up at rest"));
        for raise in [-1.0, 0.2, 0.4, 0.7, 1.0] {
            for knit in [-1.0, -0.5, 0.0, 0.25, 0.5, 1.0] {
                let what = format!("{up} up, raise {raise}, knit {knit}");
                stays(&toy, &BROWS, acting(raise, knit), &what);
            }
        }
    }
}

#[test]
fn a_brow_under_the_edge_of_the_hair_goes_no_deeper_as_it_rises() {
    for up in [0.03, 0.05] {
        let toy = browed("person", up, 1.0);
        let Some(toy) = &toy else {
            assert!(toy.is_some());
            continue;
        };
        for right in [false, true] {
            let under = |face: Face| lies(toy, &BROWS, face, right).map_or(1.0, |(under, _)| under);
            let rest = under(Face::default());
            for raise in [0.2, 0.4, 0.7, 1.0] {
                for knit in [0.0, 0.25, 0.5, 1.0] {
                    let now = under(acting(raise, knit));
                    assert!(now < rest + 0.03, "{up} up: {now}, {rest} at rest");
                }
            }
        }
    }
}
