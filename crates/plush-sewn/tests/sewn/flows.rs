use loom_render::Vec3;
use plush_loom::{Look, Talk};
use plush_sewn::toy::seated;
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Sewn};
use plushspec::PlushRigPose;
use plushspec::rig::blend;

use super::solid::Solid;
use super::{idle, plain};
use crate::toys;

const WINGS: std::ops::Range<usize> = 16..20;
const HALVES: usize = 5;
const WIDEST: usize = 2;

struct Cloth(Solid);

impl Cloth {
    fn of(toy: &Sewn, first: usize) -> Self {
        let whole = Solid::of(toy.meshes(false), |_| true);
        let hangs = |skin: &loom_render::Skin| {
            let pulls = skin.joints.iter().zip(skin.weights);
            let own = pulls.filter(|(joint, _)| usize::from(**joint) >= first);
            own.map(|(_, weight)| weight).sum::<f32>() > 0.9
        };
        let on = whole.at.iter().zip(&whole.skins);
        let on = on.filter(|(_, skin)| hangs(skin)).step_by(5);
        let (at, skins): (Vec<_>, Vec<_>) = on.map(|(p, skin)| (*p, *skin)).unzip();
        assert!(at.len() > 20, "no cloth hangs");
        let tris = Vec::new();
        Self(Solid { at, skins, tris })
    }
}

fn apart(a: &[Vec3], b: &[Vec3]) -> f32 {
    let far = a.iter().zip(b).map(|(a, b)| a.distance(*b));
    far.fold(0.0, f32::max)
}

fn leap(steps: u16, at: impl Fn(f32) -> Vec<Vec3>) -> f32 {
    let time = |i: u16| f32::from(i) / f32::from(steps);
    let all: Vec<_> = (0..=steps).map(|i| (time(i), at(time(i)))).collect();
    let mut wide: Vec<_> = all.iter().zip(all.iter().skip(1)).collect();
    wide.sort_by(|a, b| apart(&b.0.1, &b.1.1).total_cmp(&apart(&a.0.1, &a.1.1)));
    let still = wide.into_iter().take(WIDEST).map(|(from, to)| {
        let (mut from, mut to) = (from.clone(), to.clone());
        for _ in 0..HALVES {
            let time = f32::midpoint(from.0, to.0);
            let middle = (time, at(time));
            if apart(&from.1, &middle.1) > apart(&middle.1, &to.1) {
                to = middle;
            } else {
                from = middle;
            }
        }
        apart(&from.1, &to.1)
    });
    still.fold(0.0, f32::max)
}

fn flows(name: &str, pattern: &Pattern, garment: Garment) {
    let bare = Sewn::new(pattern).palette(&idle(), &plain()).len();
    let toy = Sewn::dressed(pattern, &Outfit::default().with(garment));
    let cloth = Cloth::of(&toy, bare);
    let shape = pattern.shape();
    for seat in [0.0, 0.4 * shape.rig.hips[1]] {
        let sat = seated(&shape, &idle(), seat);
        let bound = |motion: &str, steps, ways: &[bool], pose: &dyn Fn(f32) -> PlushRigPose| {
            for &near in ways {
                let far = leap(steps, |t| {
                    let palette = if near {
                        toy.palette(&pose(t), &plain())
                    } else {
                        toy.far_palette(&pose(t), &plain())
                    };
                    cloth.0.posed(&palette).at
                });
                let far = far / toy.height();
                assert!(
                    far < 0.02,
                    "{name} on {seat}, {motion}, near {near}: the cloth leaps {far}"
                );
            }
        };
        bound("sitting down", 60, &[true, false], &|t| {
            blend(&idle(), &sat, t)
        });
        for talk in Talk::ALL {
            bound(&format!("{talk:?}"), 24, &[true], &|t| talk.sample(&sat, t));
        }
    }
}

#[test]
fn bug_100_cloth_never_leaps_when_a_toy_sits_down_or_talks_on_its_seat() {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            scope.spawn(move || {
                flows(name, &pattern, Garment::robe(felt));
                flows(name, &pattern, Garment::coat(felt));
            });
        }
    });
}

#[test]
fn bug_100_a_wing_never_leaps_as_it_spreads_over_hanging_cloth() {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let winged = toys::all()
        .into_iter()
        .filter(|(name, _)| *name == "winged");
    let cuts = [Garment::cape, Garment::coat, Garment::robe];
    let mut swept = 0_u16;
    for (name, pattern) in winged {
        let shape = pattern.shape();
        for cut in cuts {
            let toy = Sewn::dressed(&pattern, &Outfit::default().with(cut(felt)));
            for pose in [idle(), seated(&shape, &idle(), 0.0)] {
                let far = leap(200, |wing_spread| {
                    let look = Look {
                        wing_spread,
                        ..plain()
                    };
                    let palette = toy.palette(&pose, &look);
                    let wings = palette.get(WINGS).unwrap_or_default();
                    let ends = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
                    let on = wings.iter();
                    on.flat_map(|by| ends.map(|p| by.transform_point3(p)))
                        .collect()
                });
                assert!(far < 0.02, "{name}: a wing leaps {far}");
                swept += 1;
            }
        }
    }
    assert_eq!(swept, 6);
}

#[test]
fn bug_100_a_hoods_trim_has_no_notch_beside_raised_eyes() {
    for (name, pattern) in toys::all() {
        let hood = Garment::hood(Fabric::FELT.dyed([0.5; 3]));
        let hood = hood.trimmed(Fabric::METAL.dyed([0.5; 3]));
        let toy = Sewn::dressed(&pattern, &Outfit::default().with(hood));
        let trim = Solid::of(toy.meshes(true), |fabric| fabric == Fabric::METAL);
        let (tall, eye) = (toy.height(), toy.eye_height());
        let back = |i: u16| {
            let y = eye + (f32::from(i) * 0.004 - 0.12) * tall;
            let edges = trim.tris.iter().flat_map(|tri| {
                let [a, b, c] = trim.corners(tri);
                [(a, b), (b, c), (c, a)]
            });
            let on = edges.filter(|(a, b)| a.x > 0.0 && (a.y - y) * (b.y - y) < 0.0);
            let on = on.map(|(a, b)| a.lerp(b, (y - a.y) / (b.y - a.y)).z);
            on.fold(f32::MAX, f32::min)
        };
        let all: Vec<f32> = (0..36).map(back).collect();
        let steps = all.iter().zip(all.iter().skip(1));
        let steps = steps.filter(|(a, b)| a.max(**b) < f32::MAX);
        let steps: Vec<f32> = steps.map(|(a, b)| (a - b).abs() / tall).collect();
        let most = steps.iter().copied().fold(0.0, f32::max);
        assert!(
            steps.len() > 10 && most < 0.008,
            "{name}: the trim's edge steps {most}"
        );
    }
}
