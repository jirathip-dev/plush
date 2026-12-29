use super::super::cut::{Garment, hides};
use crate::pattern::Bone;
use crate::stuff::Fabric;

#[test]
fn it_is_a_narrow_band() {
    let own = Garment::belt(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Hips) < 0.2 && hides(own, Bone::Arm) < 0.01);
}

#[test]
fn they_cover_the_feet_and_not_the_body() {
    let own = Garment::boots(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Foot) > 0.7);
    assert!(hides(own, Bone::Hips) < 0.01);
}

#[test]
fn it_covers_the_chest_and_leaves_the_arms() {
    let own = Garment::breastplate(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Hips) > 0.1);
    assert!(hides(own, Bone::Arm) < 0.01);
}

#[test]
fn its_collar_hides_little() {
    let own = Garment::cape(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Hips) < 0.3 && hides(own, Bone::Leg) < 0.01);
}

#[test]
fn it_leaves_the_front_open() {
    let own = Garment::coat(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Hips) > 0.2);
    assert!(hides(own, Bone::Hips) < hides(Garment::tunic(own.stuff), Bone::Hips));
}

#[test]
fn they_cover_the_paws_and_not_the_shoulders() {
    let own = Garment::gloves(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Fore) > 0.4);
    assert!(hides(own, Bone::Arm) < 0.2);
}

#[test]
fn it_covers_the_crown_alone() {
    let own = Garment::helm(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Head) > 0.15 && hides(own, Bone::Head) < 0.7);
    assert!(hides(own, Bone::Ear) + hides(own, Bone::Hips) < 0.01);
}

#[test]
fn it_covers_the_head_but_not_the_face_or_paws() {
    let own = Garment::hood(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Head) > 0.3 && hides(own, Bone::Head) < 0.9);
    assert!(hides(own, Bone::Fore) + hides(own, Bone::Leg) < 0.01);
}

#[test]
fn it_covers_the_arms_and_not_the_head() {
    let own = Garment::robe(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Fore) > 0.2);
    assert!(hides(own, Bone::Head) < 0.01);
}

#[test]
fn it_only_hangs_and_hides_no_body() {
    let own = Garment::skirt(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Hips) < 0.01);
}

#[test]
fn they_cover_the_legs_and_not_the_feet_or_arms() {
    let own = Garment::trousers(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Leg) > 0.6);
    assert!(hides(own, Bone::Foot) + hides(own, Bone::Arm) < 0.01);
}

#[test]
fn it_covers_the_chest_and_not_the_head_or_feet() {
    let own = Garment::tunic(Fabric::FELT.dyed([0.5; 3]));
    assert!(hides(own, Bone::Hips) > 0.3 && hides(own, Bone::Arm) > 0.5);
    assert!(hides(own, Bone::Head) + hides(own, Bone::Foot) < 0.01);
}
