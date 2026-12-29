use super::*;
use crate::count::{mirrored, tests::velvet};
use plush_loom::Idle;
use plushspec::rig::Frame;

#[cfg(not(target_family = "wasm"))]
pub(crate) mod any;
#[cfg(not(target_family = "wasm"))]
mod property_joints;
mod rungs;

fn pattern() -> Pattern {
    Pattern {
        wing_fold: 0.4,
        ..velvet()
    }
}

fn of(pose: &PlushRigPose, look: &Look) -> Frames {
    Frames::of(&pattern(), pose, look)
}

fn posed() -> PlushRigPose {
    PlushRigPose {
        y: 0.1,
        view: 25.0,
        lean: 12.0,
        roll: -7.0,
        head: [8.0, -20.0, 5.0],
        elbow_l: 25.0,
        elbow_r: 40.0,
        knee_l: 30.0,
        tail: 9.0,
        ..PlushRigPose::default()
    }
}

fn same(a: Mat4, b: Mat4) -> bool {
    a.abs_diff_eq(b, 1e-5)
}

fn turned(angle: f32, at: Vec3) -> Mat4 {
    Mat4::from_translation(at) * Mat4::from_rotation_z(angle)
}

#[test]
fn every_slot_of_the_palette_belongs_to_one_bone_or_one_rung() {
    let bones = Bone::ALL.into_iter().flat_map(|bone| {
        let sides: &[bool] = if bone.paired() {
            &[false, true]
        } else {
            &[false]
        };
        sides.iter().map(move |right| joint(bone, *right))
    });
    assert!(bones.eq(0..BONES), "the bones come first, in order");
    let rungs = Bone::links().flat_map(|link| {
        let sides: &[bool] = if link.paired() {
            &[false, true]
        } else {
            &[false]
        };
        let all = sides.iter().map(move |right| (link, *right));
        all.flat_map(|(link, right)| (1..RUNGS).map(move |rung| link.rung(right, rung)))
    });
    assert!(rungs.eq(BONES..BODY), "then each link's rungs, in order");
    for link in Bone::links() {
        let (parent, child) = (link.parent(), link);
        for right in [false, true] {
            assert_eq!(link.rung(right, 0), joint(parent, right));
            assert_eq!(link.rung(right, RUNGS), joint(child, right));
            assert_eq!(link.rung(right, RUNGS + 1), joint(child, right));
        }
    }
    assert_eq!(joint(Bone::Head, true), joint(Bone::Head, false));
}

#[test]
fn a_slot_is_known_by_the_bone_it_is_nearest() {
    for bone in Bone::ALL {
        for right in [false, true] {
            let known = bone_of(joint(bone, right));
            assert_eq!(known, Some((bone, right && bone.paired())));
        }
    }
    let of = |link: Bone, right, rung| bone_of(link.rung(right, rung));
    assert_eq!(of(Bone::Fore, true, 1), Some((Bone::Arm, true)));
    assert_eq!(of(Bone::Fore, false, 1), Some((Bone::Arm, false)));
    assert_eq!(of(Bone::Fore, true, 2), Some((Bone::Fore, true)));
    assert_eq!(of(Bone::Fore, true, 3), Some((Bone::Fore, true)));
    assert_eq!(of(Bone::Leg, true, 1), Some((Bone::Hips, false)));
    assert_eq!(of(Bone::Ear, true, 1), Some((Bone::Head, false)));
    assert_eq!(of(Bone::Jaw, false, 1), Some((Bone::Head, false)));
    assert_eq!(of(Bone::Head, false, 3), Some((Bone::Head, false)));
    assert_eq!(bone_of(BODY), None);
}

#[test]
fn each_bone_stands_where_the_rigs_own_skeleton_puts_it() {
    let (pattern, pose) = (pattern(), posed());
    let own = Frames::of(&pattern, &pose, &Look::default());
    let sk = pattern.rig.skeleton(&pose, 0.0, 0.0);
    let on = |bone, frames: [Frame; 2]| {
        for (right, frame) in [false, true].into_iter().zip(frames) {
            assert!(same(own.bone(bone, right), frame_mat4(&frame)), "{bone:?}");
        }
    };
    on(Bone::Hips, [sk.hips; 2]);
    on(Bone::Head, [sk.head; 2]);
    on(Bone::Arm, sk.arm);
    on(Bone::Fore, sk.fore);
    on(Bone::Leg, sk.leg);
    on(Bone::Shin, sk.shin);
    on(Bone::Foot, sk.shoe);
    let hips = frame_mat4(&sk.hips);
    let tail = Vec3::from(pattern.rig.tail_root);
    let tail = Mat4::from_translation(tail) * Mat4::from_rotation_x(9_f32.to_radians());
    assert!(same(own.bone(Bone::Tail, false), hips * tail));
    let stand = Mat4::from_translation(Vec3::Y * 0.1) * Mat4::from_rotation_y(25_f32.to_radians());
    assert!(same(own.stand, stand), "{} {stand}", own.stand);
}

#[test]
fn breath_widens_the_hips_alone_and_sway_turns_the_tail_alone() {
    let still = of(&posed(), &Look::default());
    let idle = |breath, sway| {
        let idle = Idle {
            breath,
            sway,
            ..Idle::default()
        };
        of(
            &posed(),
            &Look {
                idle,
                ..Look::default()
            },
        )
    };
    let changed = |now: &Frames| -> Vec<Bone> {
        let own = |bone: &Bone| now.bone(*bone, true) != still.bone(*bone, true);
        Bone::ALL.into_iter().filter(own).collect()
    };
    let by = |now: &Frames, bone| still.bone(bone, true).inverse() * now.bone(bone, true);
    for (breath, wide) in [
        (1.0, 1.012),
        (0.5, 1.006),
        (-1.0, 0.988),
        (9.0, 1.012),
        (-9.0, 0.988),
    ] {
        let now = idle(breath, 0.0);
        assert_eq!(changed(&now), [Bone::Hips]);
        let size = Mat4::from_scale(Vec3::new(wide, 1.0, wide));
        assert!(same(by(&now, Bone::Hips), size), "{breath}");
    }
    for (sway, turn) in [(1.0, 0.16), (0.5, 0.08), (-9.0, -0.16)] {
        let now = idle(0.0, sway);
        assert_eq!(changed(&now), [Bone::Tail]);
        assert!(same(by(&now, Bone::Tail), Mat4::from_rotation_y(turn)));
    }
    assert_eq!(idle(f32::NAN, f32::NAN), still);
}

#[test]
fn an_open_mouth_drops_the_jaw_and_bouncing_ears_flick_back() {
    let (pattern, pose) = (pattern(), posed());
    let mut look = Look::default();
    look.face.open = 0.5;
    look.ear_bounce = 0.1;
    let own = of(&pose, &look);
    let head = own.bone(Bone::Head, false).inverse();
    let jaw = Mat4::from_translation(pattern.jaw) * Mat4::from_rotation_x(0.21);
    assert!(same(head * own.bone(Bone::Jaw, false), jaw));
    let ear = |look: &Look, right| head * of(&pose, look).bone(Bone::Ear, right);
    for (bounce, turn) in [(0.1, -0.5), (9.0, -1.0), (-9.0, 1.0), (f32::NAN, 0.0)] {
        look.ear_bounce = bounce;
        let turn = Mat4::from_rotation_x(turn);
        let [left, right] = [mirrored(pattern.ear), pattern.ear].map(Mat4::from_translation);
        assert!(same(ear(&look, false), left * turn), "{bounce}");
        assert!(same(ear(&look, true), right * turn), "{bounce}");
    }
}

#[test]
fn wings_fold_beside_the_body_and_open_wide_with_the_tips() {
    let (pattern, pose) = (pattern(), posed());
    let hips = frame_mat4(&pattern.rig.skeleton(&pose, 0.0, 0.0).hips);
    let spreads = [
        (0.0, -1.05, pattern.wing_out, -0.31),
        (1.0, -0.25, 1.75, 0.19),
        (0.5, -0.65, f32::midpoint(pattern.wing_out, 1.75), -0.06),
        (9.0, -0.25, 1.75, 0.19),
    ];
    for (spread, back, out, tip) in spreads {
        let look = Look {
            wing_spread: spread,
            ..Look::default()
        };
        let own = of(&pose, &look);
        for (right, side) in [(false, -1.0), (true, 1.0)] {
            let at = pattern.wing * Vec3::new(side, 1.0, 1.0);
            let wing = Mat4::from_translation(at)
                * Mat4::from_rotation_y(side * back)
                * Mat4::from_rotation_z(side * out);
            assert!(same(own.bone(Bone::Wing, right), hips * wing), "{spread}");
            let folded = turned(side * tip, Vec3::Y * -0.4);
            assert!(same(own.bone(Bone::Tip, right), hips * wing * folded));
        }
    }
}

#[test]
fn a_toy_rests_facing_ahead_with_its_limbs_a_little_out() {
    let pattern = pattern();
    let rest = Frames::rest(&pattern);
    let at = |bone, right| rest.bone(bone, right);
    assert!(same(rest.stand, Mat4::IDENTITY));
    let hips = Mat4::from_translation(Vec3::from(pattern.rig.hips));
    assert!(same(at(Bone::Hips, false), hips));
    let turn = |x: f32, y: f32, z: f32| {
        let [x, y, z] = [x, y, z].map(f32::to_radians);
        Mat4::from_rotation_x(x) * Mat4::from_rotation_y(y) * Mat4::from_rotation_z(z)
    };
    let looks = |bone, right, wanted: Mat4| {
        let own = Mat4 {
            w_axis: wanted.w_axis,
            ..at(bone, right)
        };
        assert!(same(own, wanted), "{bone:?} {right}: {own} {wanted}");
    };
    for (right, side) in [(false, -1.0), (true, 1.0)] {
        looks(Bone::Arm, right, turn(-34.0, 0.0, 74.0 * side));
        looks(Bone::Leg, right, turn(0.0, 0.0, 9.0 * side));
        let foot = turn(0.0, 0.0, 9.0 * side) * turn(0.0, 14.0 * side, 0.0);
        looks(Bone::Foot, right, foot);
    }
    let folded = turned(0.0, Vec3::Y * -0.4);
    assert!(same(at(Bone::Tip, true), at(Bone::Wing, true) * folded));
    let jaw = at(Bone::Head, false) * Mat4::from_translation(pattern.jaw);
    assert!(same(at(Bone::Jaw, false), jaw));
}

#[test]
fn a_lifted_wing_turns_about_its_own_root_and_takes_its_tip_along() {
    let before = of(&posed(), &Look::default());
    let mut now = before.clone();
    now.lift_wing(true, 0.4);
    let turn = Mat4::from_rotation_x(0.4);
    let (wing, tip) = (before.bone(Bone::Wing, true), before.bone(Bone::Tip, true));
    assert!(same(now.bone(Bone::Wing, true), wing * turn));
    let on = wing.inverse() * tip;
    assert!(same(now.bone(Bone::Tip, true), wing * turn * on));
    let left = |frames: &Frames| [Bone::Wing, Bone::Tip].map(|bone| frames.bone(bone, false));
    assert_eq!(left(&now), left(&before));
    let at = before.origin(Bone::Wing, true);
    assert!(at.distance(wing.transform_point3(Vec3::ZERO)) < 1e-6 && at.length() > 0.1);
}

#[test]
fn a_turned_bone_stays_where_it_is_joined_on_and_turns_no_other() {
    let was = of(&posed(), &Look::default());
    let by = Mat4::from_rotation_x(0.4);
    for (bone, right) in [(Bone::Ear, false), (Bone::Ear, true), (Bone::Tail, false)] {
        let mut now = was.clone();
        now.turn(bone, right, by);
        assert!(same(now.bone(bone, right), was.bone(bone, right) * by));
        assert_eq!(now.origin(bone, right), was.origin(bone, right));
        let changed = was.at.iter().zip(&now.at).filter(|(was, now)| was != now);
        assert_eq!(changed.count(), 1, "{bone:?}");
    }
}
