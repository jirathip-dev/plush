use super::super::weave::tiles;
use super::*;

macro_rules! each {
    ($test:ident, $check:expr; $($own:ident: $fabric:ident,)*) => {$(
        mod $own {
            use super::*;

            #[test]
            fn $test() {
                let check: fn(Fabric) -> bool = $check;
                assert!(check(Fabric::$fabric));
            }
        }
    )*};
}

each! {
    its_relief_tiles, tiles;
    boiled: BOILED,
    cloth: CLOTH,
    corduroy: CORDUROY,
    felt: FELT,
    knit: KNIT,
    lambswool: LAMBSWOOL,
    leather: LEATHER,
    metal: METAL,
    shaggy: SHAGGY,
    velvet: VELVET,
}

each! {
    its_relief_tiles, flat;
    gloss: GLOSS,
}

each! {
    it_is_smooth_and_has_no_fibres, |own| flat(own) && own.coat(1.0, true).is_none();
    tin: TIN,
    vinyl: VINYL,
}

fn flat(own: Fabric) -> bool {
    !tiles(own) && (own.weave().height)(0.3, 0.7) > 0.99
}

#[test]
fn threads_go_over_and_under_in_turn() {
    let near = |x, y, wanted: f32| (weave(x, y) - wanted).abs() < 1e-3;
    assert!(near(0.5, 0.5, 1.0) && near(1.5, 0.5, 1.0));
    assert!(near(0.5, 0.0, 0.55) && near(0.5, 1.0, 0.0));
    assert!(near(1.0, 0.5, 0.55) && near(0.0, 0.5, 0.0));
    assert!(near(-1e-9, 0.5, 0.55) && near(0.5, -1e-9, 0.0));
}

#[test]
fn a_stitch_reaches_into_the_rows_over_and_under_it() {
    let near = |up: f32, x: f32| stitch(x / 4.0, up / 4.0);
    let aside = |up: f32| 0.58 + 0.26 * up;
    assert!(near(0.10, aside(1.22)) > 0.5);
    assert!(near(0.95, aside(0.07)) > 0.4);
    assert!((near(0.56, aside(0.68)) - 1.0).abs() < 1e-5);
}

fn standing(own: &Weave) -> Option<[f32; 5]> {
    let fibres = |own: Pile| [own.length, own.width, own.curl, own.lean, own.density];
    own.pile.map(fibres)
}

#[test]
#[rustfmt::skip]
fn every_fabric_keeps_its_own_look() {
    let soft = |sheen, roughness, rim| Shine::Soft { sheen, roughness, rim };
    let hard = |roughness, metallic, bump| Shine::Hard { roughness, metallic, bump };
    let long = Some([0.046, 0.0058, 0.85, 0.55, 17_000.0]);
    let [boiled, lamb] = [Wool::BOILED, Wool::LAMBSWOOL].map(|own| {
        let pile = own.pile();
        Some([pile.length, pile.width, pile.curl, pile.lean, pile.density])
    });
    let felt = Some([0.012, 0.0014, 1.0, 0.55, 5_000.0]);
    let knit = Some([0.013, 0.0013, 1.0, 0.45, 3_500.0]);
    let velvet = Some([0.015, 0.0034, 0.35, 0.72, 26_000.0]);
    let looks = [
        (Fabric::BOILED, "boiled", boiled, [0.05, 0.55], None, 5.0, soft(0.05, 0.95, 0.55), true),
        (Fabric::CLOTH, "cloth", None, [0.022, 0.74], None, 5.0, soft(0.03, 0.88, 0.20), false),
        (Fabric::CORDUROY, "corduroy", None, [0.075, 0.45], Some(0.030), 4.0, soft(0.1, 0.85, 0.40), false),
        (Fabric::FELT, "felt", felt, [0.03, 0.80], None, 3.0, soft(0.04, 0.95, 0.35), false),
        (Fabric::GLOSS, "gloss", None, [0.0, 1.0], None, 4.0, hard(0.16, 0.0, 0.0), true),
        (Fabric::KNIT, "knit", knit, [0.055, 0.42], Some(0.036), 4.0, soft(0.05, 0.92, 0.35), false),
        (Fabric::LAMBSWOOL, "lambswool", lamb, [0.05, 0.55], None, 5.0, soft(0.05, 0.95, 0.55), true),
        (Fabric::LEATHER, "leather", None, [0.028, 0.78], None, 4.0, soft(0.02, 0.55, 0.12), false),
        (Fabric::METAL, "metal", None, [0.02, 0.92], None, 4.0, hard(0.34, 0.75, 0.5), true),
        (Fabric::SHAGGY, "shaggy", long, [0.05, 0.55], None, 5.0, soft(0.05, 0.95, 0.55), true),
        (Fabric::TIN, "tin", None, [0.0, 1.0], None, 1.0, hard(0.36, 0.45, 0.0), true),
        (Fabric::VELVET, "velvet", velvet, [0.012, 0.86], None, 4.0, soft(0.16, 0.85, 0.60), false),
        (Fabric::VINYL, "vinyl", None, [0.0, 1.0], None, 1.0, soft(0.045, 0.42, 0.22), true),
    ];
    for (fabric, name, pile, relief, gauge, tiles, shine, far) in looks {
        let own = fabric.weave();
        assert_eq!((own.name, own.gauge, own.shine, own.far), (name, gauge, shine, far));
        assert_eq!((standing(own), own.relief, own.tiles), (pile, relief, tiles), "{name}");
    }
}

#[test]
fn only_a_wool_has_the_recipe_of_a_wool() {
    assert_eq!(Fabric::BOILED.weave().wool, Some(Wool::BOILED));
    assert_eq!(Fabric::LAMBSWOOL.weave().wool, Some(Wool::LAMBSWOOL));
    assert!(Fabric::SHAGGY.weave().wool.is_none() && Fabric::FELT.weave().wool.is_none());
}
