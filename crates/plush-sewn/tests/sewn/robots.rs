use loom_render::Vec3;
use plush_sewn::pattern::{Antenna, Bone, Build, Form, Piece};
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Prop, Sewn, SewnMesh, Stuff};

use super::dents::beside;
use super::solid::{Solid, away};
use crate::baked;
use crate::toys;

const KNOB: f32 = 0.04;
const HEADS: [Vec3; 5] = [
    Vec3::new(0.82, 0.74, 0.74),
    Vec3::new(0.62, 0.48, 0.48),
    Vec3::new(1.0, 0.74, 0.74),
    Vec3::new(0.9, 0.6, 0.6),
    Vec3::new(0.5, 0.74, 0.6),
];

fn tin() -> Stuff {
    Fabric::TIN.dyed([0.5; 3])
}

fn green() -> Stuff {
    Fabric::METAL.dyed([0.0, 1.0, 0.0])
}

fn blue() -> Stuff {
    Fabric::TIN.dyed([0.0, 0.0, 1.0])
}

fn block(square: f32) -> Pattern {
    sized(Build::default().head, square)
}

fn sized(head: Vec3, square: f32) -> Pattern {
    let build = Build {
        head,
        square,
        ..Build::default()
    };
    build.pattern(tin())
}

fn antennas(pattern: Pattern, [spread, lean]: [f32; 2]) -> Pattern {
    pattern.antenna(&Antenna {
        length: 0.2,
        round: [0.012, KNOB],
        spread,
        lean,
        back: 0.0,
        stuff: blue(),
    })
}

fn shown(toy: &Sewn, near: bool) -> Vec<Solid> {
    let own = Solid::dyed(toy.meshes(near), |colour| colour == [0, 0, 255, 255]);
    own.pieces()
}

#[test]
fn an_antenna_is_a_pair_or_one_on_the_crown_or_on_the_left() {
    for (spread, sides) in [
        (30.0, vec![-1.0, 1.0]),
        (0.0, vec![0.0]),
        (-30.0, vec![-1.0]),
    ] {
        for square in [0.0, 1.0] {
            let toy = baked::bare(&antennas(block(square), [spread, 0.0]));
            for near in [true, false] {
                let mut found = Vec::new();
                for own in shown(&toy, near) {
                    let (low, high) = own.box_of();
                    let middle = f32::midpoint(low.x, high.x);
                    let wide = high.x - low.x;
                    assert!((0.7..1.05).contains(&(wide / (2.0 * KNOB))), "{wide}");
                    assert!((high.y - toy.height()).abs() < 1e-3, "{high}");
                    let side = if middle.abs() < 0.01 { 0.0 } else { middle };
                    found.push(if side == 0.0 { 0.0 } else { side.signum() });
                }
                found.sort_by(f32::total_cmp);
                assert_eq!(found, sides, "{spread} {square} near={near}");
            }
        }
    }
}

#[test]
fn an_antenna_leans_out_on_either_side() {
    let out = |spread: f32, lean: f32| {
        let toy = baked::bare(&antennas(block(1.0), [spread, lean]));
        let left = shown(&toy, true).into_iter().map(|own| own.box_of());
        let left: Vec<_> = left.filter(|(low, high)| low.x + high.x < 0.0).collect();
        assert_eq!(left.len(), 1, "{spread} {lean}");
        left.first().map_or(0.0, |(low, _)| -low.x)
    };
    for spread in [28.0, 60.0] {
        let far = [-20.0, 0.0, 20.0].map(|lean| {
            let (one, pair) = (out(-spread, lean), out(spread, lean));
            assert!((one - pair).abs() < 1e-4, "{spread} {lean}: {one} {pair}");
            one
        });
        assert!(far.is_sorted_by(|a, b| b - a > 0.02), "{spread}: {far:?}");
    }
}

fn over_the_head() -> [(&'static str, Outfit); 4] {
    let metal = Fabric::METAL.dyed([0.5; 3]);
    let hat = Prop::tall_hat(metal, metal);
    [
        ("hood", Outfit::default().with(Garment::hood(metal))),
        ("helm", Outfit::default().with(Garment::helm(metal))),
        ("hat", Outfit::default().bearing(hat)),
        ("small hat", Outfit::default().bearing(hat.sized(0.5))),
    ]
}

fn headwear(toy: &Sewn, near: bool) -> Solid {
    let worn = toy.meshes(near).iter();
    let worn = worn.filter(|mesh| mesh.fabric == Fabric::METAL);
    let worn: Vec<_> = worn.cloned().collect();
    Solid::dyed(&worn, |[r, _, b, _]| b < r.saturating_add(20))
}

#[test]
fn what_is_worn_over_the_head_leaves_an_antenna_out() {
    beside(over_the_head(), |(name, outfit)| {
        for (head, square) in [(HEADS[0], 0.0), (HEADS[0], 1.0), (HEADS[1], 1.0)] {
            for at in [[20.0, 0.0], [60.0, 0.0], [-60.0, 0.0], [60.0, -30.0]] {
                let pattern = antennas(sized(head, square), at);
                let toy = baked::dressed(&pattern, &outfit);
                for near in [true, false] {
                    let count = shown(&toy, near).len();
                    assert_eq!(count, 0, "{name} {head} {square} {at:?} near={near}");
                }
            }
        }
    });
}

#[test]
fn no_antenna_that_shows_goes_through_what_is_worn_over_the_head() {
    let spreads = [-90.0, -60.0, -20.0, 0.0, 40.0, 60.0, 75.0, 90.0, 110.0];
    beside(over_the_head(), |(name, outfit)| {
        let mut left = 0;
        for (head, square) in [(HEADS[0], 0.0), (HEADS[0], 1.0), (HEADS[1], 1.0)] {
            for lean in [-60.0, -30.0, 0.0, 30.0, 60.0, 90.0] {
                let bare = sized(head, square);
                let all = |own: Pattern, spread: &f32| antennas(own, [*spread, lean]);
                let toy = baked::dressed(&spreads.iter().fold(bare, all), &outfit);
                for near in [true, false] {
                    let worn = headwear(&toy, near);
                    let own = shown(&toy, near);
                    left += own.len();
                    let met = own.iter().filter(|own| own.meets(&worn)).count();
                    assert_eq!(met, 0, "{name} {head} {square} {lean} near={near}");
                }
            }
        }
        assert!(!name.ends_with("hat") || left > 20, "{name}: {left} left");
    });
}

fn pinned(pattern: Pattern, bone: Bone, at: Vec3, to: Vec3) -> Pattern {
    let [from, end] = [0.012, 0.03];
    let pin = Piece::new(bone, at, Form::Pin { to, from, end });
    let mut pattern = pattern;
    pattern.pieces.push(pin.loose(blue()));
    pattern
}

#[test]
fn a_pin_away_from_what_is_worn_over_the_head_shows() {
    let sites = [
        (Bone::Fore, -0.2, 0.06),
        (Bone::Fore, -0.1, 0.15),
        (Bone::Fore, -0.2, 0.15),
        (Bone::Leg, -0.1, 0.06),
        (Bone::Shin, -0.1, 0.15),
    ];
    for (name, outfit) in over_the_head() {
        for square in [0.0, 1.0] {
            for (bone, down, long) in sites {
                let at = Vec3::new(0.1, down, 0.0);
                let pattern = pinned(block(square), bone, at, Vec3::X * long);
                let toy = baked::dressed(&pattern, &outfit);
                for near in [true, false] {
                    let count = shown(&toy, near).len();
                    assert_eq!(count, 2, "{name} {square} {bone:?} {at} near={near}");
                }
            }
        }
    }
}

#[test]
fn a_pin_is_left_out_only_where_it_comes_close_to_what_is_worn_over_the_head() {
    let middle = |own: &Solid| {
        let (low, high) = own.box_of();
        low.midpoint(high)
    };
    beside(over_the_head(), |(name, outfit)| {
        let (mut left, mut gone) = (0, 0);
        for bone in [Bone::Head, Bone::Hips, Bone::Arm, Bone::Fore] {
            let at = match bone {
                Bone::Head => Vec3::new(0.25, 0.1, 0.0),
                Bone::Hips => Vec3::new(0.2, 0.1, 0.0),
                _ => Vec3::new(0.05, -0.08, 0.0),
            };
            let ways = [-60.0_f32, -20.0, 20.0, 50.0, 80.0].map(|up| {
                let (up, out) = up.to_radians().sin_cos();
                Vec3::new(out, up, 0.0) * 0.3
            });
            let all = |own: Pattern, to: &Vec3| pinned(own, bone, at + *to * 0.1, *to);
            let pattern = ways.iter().fold(block(1.0), all);
            let (bare, toy) = (baked::bare(&pattern), baked::dressed(&pattern, &outfit));
            for near in [true, false] {
                let (worn, own) = (headwear(&toy, near), shown(&toy, near));
                for pin in shown(&bare, near) {
                    let shows = own
                        .iter()
                        .any(|own| middle(own).distance(middle(&pin)) < 0.01);
                    let off = pin.at.iter().flat_map(|p| {
                        let tris = worn.tris.iter().map(|tri| worn.corners(tri));
                        tris.map(|corners| away(*p, corners))
                    });
                    let off = off.fold(f32::MAX, f32::min);
                    let (met, why) = (pin.meets(&worn), format!("{name} {bone:?} {off} {near}"));
                    assert!(if shows { !met } else { met || off < 0.06 }, "{why}");
                    left += usize::from(shows);
                    gone += usize::from(!shows);
                }
            }
        }
        assert!(left > 10 && gone > 1, "{name}: {left} left, {gone} gone");
    });
}

#[test]
fn a_tin_body_stays_tin_far_away_in_other_metal() {
    let metal = Fabric::METAL.dyed([0.5; 3]);
    let count = |toy: &Sewn, fabric| {
        let own = toy
            .meshes(false)
            .iter()
            .filter(|mesh| mesh.fabric == fabric);
        own.map(SewnMesh::triangles).sum::<usize>()
    };
    let outfit = Outfit::default().with(Garment::belt(metal));
    let toy = baked::dressed(&block(1.0), &outfit);
    let (body, worn) = (count(&toy, Fabric::TIN), count(&toy, Fabric::METAL));
    assert!(body > 1_000 && worn > 50, "{body} of tin, {worn} of metal");
}

fn over_the_hat(pattern: &Pattern, size: f32, near: bool) -> usize {
    let hat = Prop::tall_hat(green(), green()).sized(size);
    let toy = baked::dressed(pattern, &Outfit::default().bearing(hat));
    let hat = Solid::dyed(toy.meshes(near), |[r, g, _, _]| g > r.saturating_add(20));
    let body = Solid::dyed(toy.meshes(near), |[r, g, _, _]| g <= r.saturating_add(20));
    let (low, _) = hat.box_of();
    let high = body.at.iter().filter(|p| p.y > low.y);
    let through = high.filter(|p| {
        let over: Vec<f32> = hat.crossings(**p, Vec3::Y).collect();
        !over.is_empty() && over.iter().all(|on| *on < 0.0)
    });
    through.count()
}

#[test]
fn no_block_head_comes_through_a_tall_hat() {
    let robot = toys::all().into_iter().filter(|(name, _)| *name == "robot");
    let mut all: Vec<_> = robot.map(|(name, own)| (name.to_owned(), own)).collect();
    for square in [0.05, 0.15, 0.3, 0.45, 0.6, 0.8, 1.0] {
        let own = HEADS.map(|head| (format!("{head} {square}"), sized(head, square)));
        all.extend(own);
    }
    beside(all, |(name, pattern)| {
        for (size, near) in [(1.0, true), (1.0, false), (0.5, true), (2.0, true)] {
            let through = over_the_hat(&pattern, size, near);
            assert_eq!(through, 0, "{name}: over the brim at {size} near={near}");
        }
    });
}
