use super::*;
use crate::count::tests::any::{config, number, vec3, way};
use crate::toy::probe::met;
use proptest::prelude::*;

const EDGE: f32 = 2e-5;

fn share(is: impl Fn(Vec3) -> bool) -> f32 {
    let all = sheet(Vec3::ZERO, TRUNK).at;
    float(all.iter().filter(|p| is(**p)).count()) / float(all.len())
}

fn rough() -> impl Strategy<Value = (Vec<Vec3>, Vec<Tri>)> {
    (3_usize..90).prop_flat_map(|count| {
        let corner = 0..index(count);
        (
            prop::collection::vec(vec3(1.0), count),
            prop::collection::vec(prop::array::uniform3(corner), 1..120),
        )
    })
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn wherever_the_cloth_goes_the_skin_it_left_is_what_is_told(
        slide in 0.0_f32..1.2,
        lift in -0.075_f32..0.12,
        drawn in any::<bool>(),
    ) {
        let own = dressed(&[over(0.0, 0.02)], drawn, 0.0);
        let fit = own.fit(&moved(SHIRT, Vec3::new(slide, lift, 0.0)));
        let [least, most] = [-EDGE, EDGE].map(|by| share(|p| p.x < slide + by));
        let within = |part: f32, [low, high]: [f32; 2]| part > low - 1e-3 && part < high + 1e-3;
        prop_assert!(within(fit.bare, [least, most]), "{fit:?}, {least} to {most} left");
        let deep = -(lift + 0.02);
        prop_assume!((deep - 0.012).abs() > 1e-4);
        let through = drawn && deep > 0.012;
        let through = if through { [1.0 - most, 1.0 - least] } else { [0.0; 2] };
        prop_assert!(within(fit.poking, through), "{fit:?}, {through:?} through");
    }

    #[test]
    fn a_gap_is_held_whatever_is_bare_beside_it(
        left in 0..SIDE,
        wide in 0..SIDE,
        reach in 0..SIDE,
    ) {
        let right = left + wide + 1;
        let near = |a: usize, b: usize| a.abs_diff(b) <= reach;
        let bare = |row: usize| row > left && row < right;
        let gap = |row: usize| bare(row) && right < SIDE && near(row, left) && near(row, right);
        let meant = |row: usize| bare(row) && !gap(row);
        let Skinned { at, tris, .. } = sheet(Vec3::ZERO, TRUNK);
        let rows = (0..SIDE).flat_map(|row| [row; SIDE]);
        let under = rows.clone().map(|row| Under {
            cloth: !bare(row),
            close: if bare(row) { Vec::new() } else { vec![usize::from(row > left)] },
        });
        let hem = (float(reach) + 0.5) / float(SIDE - 1);
        let held = held(&at, &tris, &under.collect::<Vec<_>>(), hem);
        for (row, held) in rows.zip(held) {
            let clear = !(0..SIDE).any(|other| meant(other) && near(row, other));
            prop_assert_eq!(held, gap(row) || clear, "row {}", row);
        }
    }

    #[test]
    fn whatever_the_palette_every_share_is_a_share(
        by in prop::collection::vec(prop::array::uniform3(number()), 24),
        hem in 0.0_f32..2.0,
    ) {
        let own = dressed(&[over(0.3, 0.02), over(-0.9, 0.03)], true, hem);
        let palette = by.into_iter().map(|by| Mat4::from_translation(by.into()));
        let fit = own.fit(&palette.collect::<Vec<_>>());
        for part in [fit.poking, fit.bare, fit.covered, fit.poking + fit.bare] {
            prop_assert!((0.0..=1.0001).contains(&part), "{fit:?}");
        }
    }

    #[test]
    fn a_net_meets_what_each_triangle_alone_meets(
        (at, tris) in rough(),
        from in vec3(1.5),
        way in way(),
        reach in 0.0_f32..3.0,
    ) {
        let place = |corner: &u32| at.get(crate::count::slot(*corner)).copied();
        let alone = tris.iter().enumerate().filter_map(|(i, [a, b, c])| {
            let corners = [place(a)?, place(b)?, place(c)?];
            met(corners, [from, way]).filter(|(far, _)| *far <= reach)?;
            Some(i)
        });
        let net = Net::new(&at, &tris);
        let mut all: Vec<usize> = net.met([from, way], reach).map(|hit| hit.tri).collect();
        all.sort_unstable();
        prop_assert_eq!(all, alone.collect::<Vec<_>>());
        for way in normals(&at, &tris) {
            prop_assert!((way.length() - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn nothing_spreads_faster_than_straight_or_slower_than_an_edge(
        (at, tris) in rough(),
        first in any::<prop::sample::Index>(),
        most in 0.0_f32..4.0,
    ) {
        let first = first.index(at.len());
        let from: Vec<bool> = (0..at.len()).map(|i| i == first).collect();
        let far = spread(&at, &tris, &from, most);
        let own = |i: usize| at.get(i).copied().zip(far.get(i).copied());
        let start = at.get(first).copied().unwrap_or_default();
        for (p, far) in at.iter().zip(&far) {
            prop_assert!(far.is_infinite() || *far <= most.max(0.0));
            prop_assert!(*far >= p.distance(start) - 1e-4);
        }
        for tri in &tris {
            let [a, b, c] = tri.map(|corner| own(crate::count::slot(corner)));
            for (from, to) in [(a, b), (b, c), (c, a), (b, a), (c, b), (a, c)] {
                let Some(((p, near), (q, far))) = from.zip(to) else { continue };
                let by = near + p.distance(q);
                prop_assert!(far <= by || by > most, "{far} past {by}");
            }
        }
    }
}
