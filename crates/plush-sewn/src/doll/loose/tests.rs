use super::*;
use crate::pattern::{Build, Pattern};
use crate::stuff::Fabric;

const EVERY: usize = 1 << 20;
const FACET: f32 = 0.15;

fn topped(piece: Piece) -> Pattern {
    let stuff = Fabric::FELT.dyed([0.5; 3]);
    let own = Piece {
        pair: false,
        ..piece.loose(stuff)
    };
    Build::default().pattern(stuff).with([own])
}

fn drawn(doll: &Doll, near: bool) -> Vec<Vec3> {
    let cover = Cover {
        hidden: &|_| false,
        fur: &|_| 1.0,
        flat: &|_| false,
        press: &|_| 0.0,
        off_cloth: &|_| f32::MAX,
        sits: &|_| f32::MIN,
        tufts: EVERY,
        coarser: 1.0,
    };
    let mut goods = Goods::default();
    doll.tufts(&mut goods, &cover, near);
    let all = goods.by.values().flat_map(|mesh| &mesh.vertices);
    all.map(|vertex| Vec3::from(vertex.at)).collect()
}

fn ends(all: &[Vec3]) -> [Vec3; 2] {
    let low = all.iter().copied().reduce(Vec3::min);
    let high = all.iter().copied().reduce(Vec3::max);
    [low, high].map(|end| end.unwrap_or(Vec3::NAN))
}

fn reads_as_drawn(piece: Piece, thick: f32) {
    let pattern = topped(piece);
    let (doll, head) = (Doll::new(&pattern), pattern.shape().head);
    let root = doll.rest.origin(Bone::Head, false);
    let [low, high] = [-0.5, 0.5].map(|side| root + head.ear.at + head.ear.size * side);
    for near in [true, false] {
        let [least, most] = ends(&drawn(&doll, near));
        let name = format!("{piece:?} near={near}: {low} {high}, drawn {least} {most}");
        assert!((least - low).min_element() > -1e-5, "{name}");
        assert!((high - most).min_element() > -1e-5, "{name}");
        let tall = [root.y + head.top, doll.top()];
        assert!(
            tall.iter().all(|top| top - most.y > -1e-5),
            "{name} {tall:?}"
        );
        if near {
            let slack = FACET * thick + 1e-5;
            assert!((least - low).max_element() < slack, "{name}");
            assert!((high - most).max_element() < slack, "{name}");
            assert!(
                tall.iter().all(|top| top - most.y < slack),
                "{name} {tall:?}"
            );
        }
    }
}

fn crests() -> Vec<(Form, f32)> {
    let mut all = vec![
        (Form::Ball(Vec3::new(0.10, 0.16, 0.24)), 0.08),
        (
            Form::Block {
                size: Vec3::new(0.16, 0.10, 0.06),
                round: 0.01,
            },
            0.08,
        ),
    ];
    let tos = [
        Vec3::new(0.0, 0.2, -0.1),
        Vec3::Y * 0.2,
        Vec3::new(0.12, 0.05, 0.1),
    ];
    let rounds = [
        [0.02, 0.02],
        [0.03, 0.01],
        [0.01, 0.03],
        [0.12, 0.03],
        [0.09, 0.12],
    ];
    for to in tos {
        for [from, end] in rounds {
            let forms = [Form::Pin { to, from, end }, Form::Bar { to, from, end }];
            all.extend(forms.map(|form| (form, from.max(end))));
        }
    }
    all
}

#[test]
fn a_loose_piece_on_the_head_is_as_tall_and_wide_as_it_is_drawn() {
    let turns = [
        Vec3::ZERO,
        Vec3::X * 90.0,
        Vec3::Z * -90.0,
        Vec3::new(20.0, -50.0, 70.0),
    ];
    for (form, thick) in crests() {
        for turn in turns {
            for flat in [0.03, 0.5, 1.0, 1.7] {
                let piece = Piece::new(Bone::Head, Vec3::Y * 0.8, form);
                reads_as_drawn(piece.turned(turn).flat(flat), thick);
            }
        }
    }
}

#[test]
fn a_loose_pin_with_a_thin_knob_ends_at_its_knob() {
    let pin = Form::Pin {
        to: Vec3::Y * 0.2,
        from: 0.03,
        end: 0.01,
    };
    let pattern = topped(Piece::new(Bone::Head, Vec3::Y * 0.36, pin));
    let doll = Doll::new(&pattern);
    let root = doll.rest.origin(Bone::Head, false).y;
    let tall = [pattern.shape().head.top, doll.top() - root];
    assert!(tall.iter().all(|top| (top - 0.57).abs() < 1e-5), "{tall:?}");
}

#[test]
fn a_loose_pin_along_its_own_z_is_as_tall_and_wide_as_it_is_drawn() {
    let tos = [
        Vec3::Z * 0.2,
        Vec3::NEG_Z * 0.2,
        Vec3::new(1e-6, -1e-6, 0.2),
        Vec3::new(0.0, 0.004, 0.2),
    ];
    let turns = [
        Vec3::ZERO,
        Vec3::X * -90.0,
        Vec3::new(-30.0, 20.0, 0.0),
        Vec3::new(-60.0, 35.0, 15.0),
    ];
    for to in tos {
        for [from, end] in [[0.02, 0.04], [0.03, 0.01]] {
            for form in [Form::Pin { to, from, end }, Form::Bar { to, from, end }] {
                for turn in turns {
                    for flat in [0.5, 1.0] {
                        let piece = Piece::new(Bone::Head, Vec3::Y * 0.8, form);
                        reads_as_drawn(piece.turned(turn).flat(flat), from.max(end));
                    }
                }
            }
        }
    }
}

#[test]
fn a_loose_pin_along_its_own_z_is_drawn_round() {
    for (to, pair) in [(Vec3::Z, false), (Vec3::NEG_Z, true)] {
        let form = Form::Pin {
            to: to * 0.2,
            from: 0.02,
            end: 0.04,
        };
        let turn = Vec3::new(-30.0, 20.0, 0.0);
        let piece = Piece::new(Bone::Head, Vec3::new(0.3, 0.8, 0.0), form).turned(turn);
        for right in [true, false].into_iter().take(1 + usize::from(pair)) {
            let own = |v: Vec3| if right { v } else { mirrored(v) };
            let spot = laid(&piece, &crate::form::solid::placed(&piece), own);
            let axes = [spot.up, spot.ahead, spot.aside];
            for (i, a) in axes.iter().enumerate() {
                assert!((a.length() - 1.0).abs() < 1e-6, "{axes:?}");
                let rest = axes.iter().skip(i + 1);
                assert!(
                    rest.map(|b| a.dot(*b)).all(|dot| dot.abs() < 1e-6),
                    "{axes:?}"
                );
            }
        }
    }
}
