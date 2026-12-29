use super::tests::WOOLLY;
use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn a_grain_is_chance_at_each_corner_of_its_cells_and_meets_itself() {
    let corner = |x, y| chance(x, y, 3);
    for (i, j) in [(0, 0), (2, 5), (7, 7)] {
        let at = |x: f32, y: f32| {
            let [u, v] = [(i, x), (j, y)].map(|(n, t)| (float(n) + t) / 8.0);
            grain(u, v, 8, 3)
        };
        let [x, y] = [i, j].map(|n| i32::try_from(n).unwrap_or(0));
        let (right, down) = ((x + 1) % 8, (y + 1) % 8);
        let own = corner(x, y);
        assert!(close(at(0.0, 0.0), own));
        assert!(close(at(0.5, 0.0), f32::midpoint(own, corner(right, y))));
        assert!(close(at(0.0, 0.5), f32::midpoint(own, corner(x, down))));
        assert!(close(
            at(0.25, 0.0),
            own + (corner(right, y) - own) * 0.156_25
        ));
        let far = [own, corner(right, y), corner(x, down), corner(right, down)];
        assert!(close(at(0.5, 0.5), far.iter().sum::<f32>() * 0.25));
        assert!(close(at(8.5, -8.0), at(0.5, 0.0)));
        assert!(close(grain(-1e-9, -1e-9, 8, 3), corner(0, 0)));
    }
}

#[test]
fn a_coat_grows_with_its_toy_and_is_thick_and_thin_sown_from_afar() {
    let coat = |unit, near| Fabric::new(&WOOLLY).coat(unit, near);
    let looks = |coat: Option<Coat>, wanted: [f32; 5]| {
        let own = coat.map(|coat| [coat.length, coat.width, coat.curl, coat.lean, coat.density]);
        let own = own.unwrap_or_default();
        assert!(
            own.iter()
                .zip(wanted)
                .all(|(a, b)| (a - b).abs() <= b * 1e-5),
            "{own:?}"
        );
    };
    looks(coat(1.0, true), [0.02, 0.002, 0.8, 0.5, 9_000.0]);
    looks(coat(2.0, true), [0.04, 0.004, 0.8, 0.5, 2_250.0]);
    looks(coat(2.0, false), [0.04, 0.008, 0.8, 0.5, 495.0]);
    assert_eq!(Fabric::FELT.coat(1.0, false), None);
    assert_eq!(Fabric::CLOTH.coat(1.0, true), None);
    let seed = |fabric: Fabric| fabric.coat(1.0, true).map(|coat| coat.seed);
    assert_eq!(seed(Fabric::FELT), Some(7));
    assert_eq!(seed(Fabric::BOILED), Some(41));
}

#[test]
fn a_fabric_keeps_clear_if_its_pile_or_its_wool_does() {
    const CLEAR: Weave = Weave {
        pile: Some(Pile {
            length: 0.02,
            width: 0.002,
            curl: 0.8,
            lean: 0.5,
            density: 9_000.0,
            wool: 0.0,
            clear: 0.01,
        }),
        ..WOOLLY
    };
    const BOTH: Weave = Weave {
        wool: Some(Wool::BOILED),
        ..WOOLLY
    };
    const NEITHER: Weave = Weave {
        wool: Some(Wool {
            clear: 0.0,
            ..Wool::BOILED
        }),
        ..WOOLLY
    };
    assert!(Fabric::new(&CLEAR).keeps_clear() && Fabric::new(&BOTH).keeps_clear());
    assert!(!Fabric::new(&NEITHER).keeps_clear() && !Fabric::new(&WOOLLY).keeps_clear());
    assert!(!Fabric::CLOTH.keeps_clear());
}

#[test]
fn a_fabric_is_known_by_its_name_and_a_colour_by_its_screen_value() {
    const TWIN: Weave = Weave {
        name: "felt",
        ..*Fabric::KNIT.weave()
    };
    assert_eq!(Fabric::new(&TWIN), Fabric::FELT);
    assert_ne!(Fabric::KNIT, Fabric::FELT);
    assert_eq!(Fabric::default(), Fabric::FELT);
    assert!(Fabric::FELT < Fabric::KNIT);
    assert_eq!(Fabric::FELT.cmp(&Fabric::new(&TWIN)), Ordering::Equal);
    assert_eq!(Fabric::KNIT.dyed([0.5; 3]).fabric, Fabric::KNIT);
    let [red, green, blue] = dye(0x00ff_8000);
    assert!(close(red, 1.0) && close(green, 0.219_520) && close(blue, 0.0));
}

#[test]
fn a_relief_is_a_tile_of_the_fabrics_own_height() {
    let (felt, knit) = (Fabric::FELT.relief(), Fabric::KNIT.relief());
    assert_eq!((felt.size, felt.rgba.len()), ((128, 128), 4 * 128 * 128));
    assert_ne!(felt.rgba, knit.rgba);
}

type Known = (Fabric, [f32; 4]);

#[test]
fn each_fabric_keeps_the_relief_it_is_drawn_with() {
    let known: [Known; 10] = [
        (Fabric::BOILED, [0.5125, 0.8591, 0.5681, 0.4523]),
        (Fabric::CLOTH, [0.5629, 0.5563, 0.6991, 0.8148]),
        (Fabric::CORDUROY, [0.5832, 0.7773, 0.8030, 0.5253]),
        (Fabric::FELT, [0.3968, 0.2342, 0.2802, 0.3598]),
        (Fabric::KNIT, [0.0223, 0.7254, 0.8925, 0.8144]),
        (Fabric::LAMBSWOOL, [0.4039, 0.4223, 0.6118, 0.4867]),
        (Fabric::LEATHER, [0.6750, 0.3991, 0.4215, 0.5812]),
        (Fabric::METAL, [0.4805, 0.4487, 0.5092, 0.3241]),
        (Fabric::SHAGGY, [0.3807, 0.3704, 0.3540, 0.4536]),
        (Fabric::VELVET, [0.3710, 0.4785, 0.4290, 0.5042]),
    ];
    let places = [(0.03, 0.07), (0.31, 0.22), (0.58, 0.83), (0.97, 0.46)];
    for (fabric, wanted) in known {
        let weave = fabric.weave();
        let own = places.map(|(u, v)| (weave.height)(u, v));
        let near = own.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-3);
        assert!(near, "{} looks new on every toy: {own:?}", weave.name);
    }
}
