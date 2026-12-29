use plush_loom::Sides;

use super::*;

#[test]
fn a_rung_lies_between_its_two_bones_about_the_joint() {
    let pivot = Vec3::new(0.2, 0.5, 0.0);
    let to = turned(0.8, Vec3::new(0.1, 0.0, 0.3));
    let near = |t, drawn| between([Mat4::IDENTITY, to], pivot, t, drawn);
    assert!(same(near(0.0, 1.0), Mat4::IDENTITY) && same(near(1.0, 1.0), to));
    let half = near(0.25, 0.5);
    let middle = pivot.lerp(to.transform_point3(pivot), 0.25);
    assert!(half.transform_point3(pivot).distance(middle) < 1e-5);
    let arm = half.transform_vector3(Vec3::X);
    assert!(arm.distance(Vec3::new(0.2_f32.cos(), 0.2_f32.sin(), 0.0) * 0.5) < 1e-5);
}

#[test]
fn a_raised_arm_draws_its_shoulder_in_and_no_other_joint() {
    let rest = Frames::rest(&pattern());
    let arms = |roll: f32| {
        let pose = PlushRigPose {
            arm_l: [0.0, -roll],
            arm_r: [0.0, roll],
            ..PlushRigPose::default()
        };
        of(&pose, &Look::default())
    };
    let thick = |now: &Frames, link: Link, right, rung| {
        let own = now.between(&rest, (link, right), [Mat4::IDENTITY; 2], rung);
        own.transform_vector3(Vec3::X).length()
    };
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    let up = arms(180.0);
    for right in [false, true] {
        assert!(close(thick(&up, Link::Shoulder, right, 2), 0.62));
        assert!(close(thick(&up, Link::Shoulder, right, 1), 0.715));
        assert!(close(thick(&up, Link::Shoulder, right, 3), 0.715));
        assert!(close(thick(&up, Link::Hip, right, 2), 1.0));
        assert!(close(thick(&arms(0.0), Link::Shoulder, right, 2), 1.0));
        let half = thick(&arms(120.0), Link::Shoulder, right, 2);
        assert!(close(half, 0.81), "{half}");
    }
}

#[test]
fn a_toy_at_rest_moves_nothing_and_a_palette_holds_every_slot() {
    let pattern = pattern();
    let rest = Frames::rest(&pattern);
    let still = rest.palette(&rest);
    assert_eq!(still.len(), BODY);
    assert!(
        still
            .iter()
            .all(|own| own.abs_diff_eq(Mat4::IDENTITY, 1e-4))
    );
    let mut look = Look::default();
    look.face.blink = Sides::both(1.0);
    let now = Frames::of(&pattern, &posed(), &look);
    let moved = now.palette(&rest);
    let own = |bone, right| now.bone(bone, right) * rest.bone(bone, right).inverse();
    let slot = |slot: usize| moved.get(slot).copied();
    assert!(slot(joint(Bone::Fore, true)).is_some_and(|m| same(m, own(Bone::Fore, true))));
    let ends = [own(Bone::Arm, true), own(Bone::Fore, true)];
    let elbow = now.between(&rest, (Link::Elbow, true), ends, 2);
    assert!(slot(Link::Elbow.rung(true, 2)).is_some_and(|m| same(m, elbow)));
}
