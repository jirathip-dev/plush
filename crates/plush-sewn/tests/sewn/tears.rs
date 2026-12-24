use loom_render::Vec3;
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Sewn, Stuff};

use super::garments;
use super::layers::{Cut, pairs};
use super::near::Near;
use super::solid::{Solid, struck};
use crate::toys;

const HOLES: f32 = 0.0005;

/// Places all over a bare toy that are seen from straight outside, as it stands and with its wings held out over clothes.
pub struct Sights {
    seen: Vec<(Vec3, Vec3, f32)>,
    all: f32,
    tall: f32,
}

impl Sights {
    pub fn of(pattern: &Pattern) -> Self {
        let metal = Fabric::METAL.dyed([0.5; 3]);
        let least = Garment::skirt(metal).long(0.0);
        let bare = Sewn::new(pattern);
        let wings_out = Sewn::dressed(pattern, &Outfit::default().with(least));
        let bodies = [&bare, &wings_out].map(|toy| {
            let body = Solid::of(toy.meshes(true), |fabric| fabric != Fabric::METAL).pieces();
            body.into_iter().next().unwrap_or_default()
        });
        let mut sights = Self {
            seen: Vec::new(),
            all: 0.0,
            tall: bare.height(),
        };
        let (off, deeper) = sights.reach();
        for tri in bodies[0].tris.iter().step_by(5) {
            let [a, b, c] = bodies[0].corners(tri);
            let out = (b - a).cross(c - a);
            let (area, along) = (out.length(), -out.normalize_or(Vec3::Y));
            let middle = (a + b + c) / 3.0;
            sights.all += area;
            let seen = bodies.iter().all(|body| {
                let met = body.met(middle - along * off, along);
                met.is_some_and(|(on, _)| (on - off).abs() < deeper)
            });
            if seen {
                sights.seen.push((middle, along, area));
            }
        }
        sights
    }

    fn reach(&self) -> (f32, f32) {
        (2.0 * self.tall, 0.012 * self.tall)
    }

    /// The share of the body where `outfit` shows the toy's inside.
    pub fn open(&self, toy: &Sewn, near: bool) -> f32 {
        let dressed = Solid::of(toy.meshes(near), |_| true);
        let close = Near::of(&dressed);
        let (off, deeper) = self.reach();
        let open = self.seen.iter().filter(|(middle, along, _)| {
            let from = *middle - *along * off;
            let covered = close.any(*middle, |tri| {
                struck(*tri, from, *along).is_some_and(|on| on > 0.0 && on < off + deeper)
            });
            !covered
                && dressed
                    .met(from, *along)
                    .is_some_and(|(on, side)| on > off + deeper && side.dot(*along) > 0.0)
        });
        open.map(|(_, _, area)| area).sum::<f32>() / self.all
    }
}

fn lifted(stuff: Stuff) -> Vec<(String, Outfit)> {
    let outers: [(&str, Cut); 5] = [
        ("trousers", Garment::trousers),
        ("boots", Garment::boots),
        ("tunic", Garment::tunic),
        ("robe", Garment::robe),
        ("hood", Garment::hood),
    ];
    let inners = [
        ("belt", Garment::belt(stuff)),
        ("cape", Garment::cape(stuff)),
    ];
    let mut all = Vec::new();
    for (under, inner) in inners {
        for (over, outer) in outers {
            let outfit = Outfit::default().with(inner).with(outer(stuff));
            all.push((format!("{under}, {over}"), outfit));
        }
    }
    for worn in garments::all() {
        let own = worn.garment.eased(3.0);
        let outfit = Outfit::default().with(own);
        all.push((format!("{} eased", worn.name), outfit));
    }
    let short = Garment::hood(stuff).long(0.2);
    let loose = Outfit::default().with(Garment::belt(stuff).eased(1.5));
    all.push(("loose belt, short hood".to_owned(), loose.with(short)));
    all
}

fn torn(metal: Stuff) -> Vec<(String, Outfit)> {
    let mut all = Vec::new();
    for worn in garments::all() {
        for torn in [0.0, 1.0] {
            let outfit = Outfit::default().with(worn.garment.torn(torn));
            all.push((format!("{} torn {torn}", worn.name), outfit));
        }
    }
    for (wears, inner, outer) in pairs() {
        let under = Outfit::default().with(inner(Fabric::CLOTH.dyed([0.5; 3])));
        all.push((wears.to_owned(), under.with(outer(metal).torn(1.0))));
    }
    all
}

fn stays_shut(outfits: fn(Stuff) -> Vec<(String, Outfit)>) {
    let metal = Fabric::METAL.dyed([0.5; 3]);
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            scope.spawn(move || {
                let sights = Sights::of(&pattern);
                for (wears, outfit) in outfits(metal) {
                    let open = sights.open(&Sewn::dressed(&pattern, &outfit), true);
                    assert!(open < HOLES, "{name} {wears}: {open} of it is open");
                }
            });
        }
    });
}

#[test]
fn no_tear_in_any_garment_opens_a_hole_into_the_toy() {
    stays_shut(torn);
}

#[test]
fn no_garment_that_stands_far_off_the_body_opens_a_hole_into_the_toy() {
    stays_shut(lifted);
}
