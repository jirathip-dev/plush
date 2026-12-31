use plush_sewn::toy::Fitted;
use plush_sewn::{Fabric, Garment, Outfit, Sewn};

use super::dents::beside;
use super::{idle, motions, named};
use crate::{baked, outfits, toys};

fn legs(trousers: f32, boots: f32) -> Outfit {
    let felt = Fabric::FELT.dyed([0.5; 3]);
    Outfit::default()
        .with(Garment::trousers(felt).long(trousers))
        .with(Garment::boots(felt).long(boots))
}

#[test]
fn boots_too_low_for_the_trousers_are_reported_on_every_toy() {
    beside(toys::all(), |(name, pattern)| {
        let bare = |outfit: &Outfit| baked::dressed(&pattern, outfit).fit(&idle()).bare;
        let (good, bad) = (bare(&legs(0.8, 0.52)), bare(&legs(0.8, 0.1)));
        assert!(good < 0.003, "{name}: {good} is bare in boots that reach");
        assert!(bad > 0.01, "{name}: only {bad} is bare in boots too low");
    });
}

#[test]
fn a_gap_is_reported_at_every_length_of_trousers_and_boots() {
    beside(toys::all(), |(name, pattern)| {
        let bare = |long, boots| {
            let toy = baked::dressed(&pattern, &legs(long, boots));
            toy.fit(&idle()).bare
        };
        for long in [0.6, 0.68, 0.74] {
            for boots in [0.1, 0.2] {
                let bare = bare(long, boots);
                assert!(bare > 0.03, "{name}, {long} over {boots}: only {bare}");
            }
        }
        let known = [("velvet", 0.13), ("robot", 0.07), ("person", 0.085)];
        for (_, least) in known.iter().filter(|(own, _)| *own == name) {
            let bare = bare(0.68, 0.1);
            assert!(bare > *least, "{name}: only {bare} of the whole gap");
        }
    });
}

#[test]
fn skin_in_a_triangle_that_is_partly_hidden_is_seen_to_poke_through() {
    for (name, least) in [("shaggy", 0.11), ("knitted", 0.045)] {
        let pattern = named(name);
        let boots = Garment::boots(Fabric::METAL.dyed([0.5; 3]));
        let toy = baked::dressed(&pattern, &Outfit::default().with(boots));
        let mut runs = motions(&pattern).into_iter();
        let run = runs.find(|(motion, _)| motion == "run 0.75");
        let fit = run.map(|(_, pose)| toy.fitting(0.03).fit(&pose));
        let poking = fit.map_or(0.0, |fit| fit.poking);
        assert!(poking > least, "{name}: only {poking} pokes through");
    }
}

#[test]
fn an_outfit_that_fits_is_told_so_though_hands_and_chin_are_bare() {
    beside(toys::all(), |(name, pattern)| {
        for (wears, outfit) in outfits::all() {
            if !["farmer", "coated"].contains(&wears) {
                continue;
            }
            let toy = baked::dressed(&pattern, &outfit);
            let fitting = toy.fitting(0.05);
            for (motion, pose) in motions(&pattern) {
                if ["idle", "Cast", "walk 0.7"].contains(&motion.as_str()) {
                    let fit = fitting.fit(&pose);
                    let good = fit.poking < 0.015 && fit.bare < 0.03;
                    assert!(good, "{name} {wears}, {motion}: {fit:?}");
                    assert!(fit.covered > 0.2 && fit.covered < 0.8, "{fit:?}");
                }
            }
        }
    });
}

#[test]
fn the_host_says_how_near_a_hem_counts() {
    let toy = baked::dressed(&named("velvet"), &legs(0.94, 0.52));
    let fit = |hem: f32| toy.fitting(hem).fit(&idle());
    let covered = [0.0, 0.02, 0.05, 0.1].map(|hem| fit(hem).covered);
    let falls = covered.windows(2).all(|two| two.first() > two.last());
    assert!(falls, "{covered:?}");
    let felt = Fabric::FELT.dyed([0.5; 3]);
    let alone = Outfit::default().with(Garment::trousers(felt));
    let alone = baked::dressed(&named("velvet"), &alone);
    assert_eq!(alone.fitting(9.0).fit(&idle()), Fitted::default());
    assert!(fit(9.0).covered < 0.01, "more than gaps: {:?}", fit(9.0));
    assert_eq!(fit(-1.0), fit(0.0));
    let usual = toy.fit(&idle());
    for hem in [0.05, f32::NAN, f32::INFINITY] {
        assert_eq!(fit(hem), usual, "{hem}");
    }
}

#[test]
fn a_bare_toy_has_nothing_to_judge() {
    let toy = Sewn::new(&named("velvet"));
    assert_eq!(toy.fit(&idle()), Fitted::default());
    assert!(toy.fitting(0.05).at_rest().all(|(.., covered)| !covered));
}
