use plush_sewn::{Baking, Outfit, Sewn};

use super::dents::beside;
use crate::{outfits, toys};

fn same(name: &str, stepped: &Sewn, whole: &Sewn) {
    for near in [true, false] {
        let same = stepped.meshes(near) == whole.meshes(near);
        assert!(same, "{name}, near {near}: the steps bake another toy");
    }
    assert_eq!(stepped.unhung(), whole.unhung(), "{name}");
}

#[test]
fn a_toy_baked_in_steps_is_the_toy_baked_at_one_go() {
    let bare = [("bare", Outfit::default())];
    let mut wears = outfits::all().into_iter().chain(bare).cycle();
    let all = toys::all().into_iter().zip(wears.by_ref());
    beside(all, |((name, pattern), (worn, outfit))| {
        let mut baking = Baking::new(&pattern, &outfit);
        let mut steps = 0;
        while baking.step() {
            steps += 1;
        }
        assert!(steps > outfit.garments.len(), "{name} {worn}: {steps}");
        assert!(!baking.step(), "{name} {worn}: a step after the last");
        let whole = Sewn::dressed(&pattern, &outfit);
        same(&format!("{name} {worn}"), &baking.finish(), &whole);
    });
}

#[test]
fn a_baking_finished_early_takes_the_steps_left() {
    let Some((name, pattern)) = toys::all().pop() else {
        return;
    };
    let whole = Sewn::new(&pattern);
    for steps in [0, 1, 4] {
        let mut baking = Baking::new(&pattern, &Outfit::default());
        for _ in 0..steps {
            assert!(baking.step(), "{name}: {steps}");
        }
        same(name, &baking.finish(), &whole);
    }
}
