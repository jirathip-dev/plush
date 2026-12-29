use super::*;
use crate::form::joints::{Frames, bone_of};
use crate::pattern::{Build, Piece};
use crate::stuff::Fabric;

mod pinned;
#[cfg(not(target_family = "wasm"))]
mod property_weigh;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn body() -> Pattern {
    let build = Build {
        arm: [0.44, 0.09, 0.10],
        ..Build::default()
    };
    let bar = |bone, to, round| Piece::bar(bone, Vec3::ZERO, to, [round; 2]);
    let pattern = build.pattern(Fabric::VELVET.dyed([0.5; 3])).with([
        bar(Bone::Tail, Vec3::Z * -0.3, 0.06),
        bar(Bone::Ear, Vec3::Y * 0.2, 0.06),
        bar(Bone::Jaw, Vec3::Z * 0.2, 0.05),
        bar(Bone::Wing, Vec3::Y * -0.3, 0.05),
        bar(Bone::Tip, Vec3::Y * -0.2, 0.04),
        Piece::ball(Bone::Tail, Vec3::Y * 0.6, Vec3::ONE).loose(Fabric::FELT.dyed([0.5; 3])),
    ]);
    Pattern {
        wing_fold: 0.4,
        ..pattern
    }
}

fn weighed(pattern: &Pattern, see: impl Fn(&Weigher)) {
    let field = Field::new(pattern, &Frames::rest(pattern));
    see(&Weigher::new(&field, pattern));
}

fn pulls(skin: Skin) -> Vec<Pull> {
    let joints = skin.joints.into_iter().map(usize::from);
    joints
        .zip(skin.weights)
        .filter(|(_, by)| *by > 0.0)
        .collect()
}

fn same(a: &[Pull], b: &[Pull], off: f32) -> bool {
    let pairs = a.iter().zip(b);
    let mut pairs = pairs.map(|((a, x), (b, y))| a == b && (x - y).abs() <= off);
    a.len() == b.len() && pairs.all(|same| same)
}

#[test]
fn a_joint_bends_over_its_own_half_on_either_side() {
    let bend = Bend {
        link: Link::Knee,
        at: Vec3::Y,
        along: Vec3::NEG_Y,
        half: 0.1,
    };
    let share = |y: f32| bend.share(Vec3::new(0.7, y, 0.0));
    for (y, wanted) in [
        (1.2, 0.0),
        (1.1, 0.0),
        (1.05, 0.156_25),
        (1.0, 0.5),
        (0.9, 1.0),
    ] {
        assert!(close(share(y), wanted), "{y}: {}", share(y));
    }
}

#[test]
fn a_ladder_shares_a_pull_between_the_two_rungs_beside_it() {
    let link = Link::Elbow;
    let of = |rung| link.rung(true, rung);
    for (t, low, part) in [(0.0, 0, 0.0), (0.375, 1, 0.5), (0.8, 3, 0.2), (1.0, 3, 1.0)] {
        let wanted = [(of(low), 0.8 * (1.0 - part)), (of(low + 1), 0.8 * part)];
        assert!(same(&ladder(link, true, t, 0.8), &wanted, 1e-6), "{t}");
    }
}

#[test]
fn a_skin_keeps_the_four_strongest_pulls_and_adds_up_to_one() {
    let own = skin([(5, 0.1), (3, 0.2), (5, 0.3), (1, 0.2), (2, 0.05), (7, 0.01)]);
    let wanted = [(5, 0.4), (1, 0.2), (3, 0.2), (2, 0.05)].map(|(own, by)| (own, by / 0.85));
    assert!(same(&pulls(own), &wanted, 1e-6), "{own:?}");
    let none = skin([]);
    assert_eq!((none.joints, none.weights), ([0; 4], [0.0; 4]));
    let least = skin([(3, 1e-7)]);
    assert!(same(&pulls(least), &[(3, 0.1)], 1e-6), "{least:?}");
    let head = rigid(Bone::Ear, true);
    assert!(same(&pulls(head), &[(joint(Bone::Ear, true), 1.0)], 0.0));
}

#[test]
fn two_skins_blend_by_their_share() {
    let (a, b) = (rigid(Bone::Hips, false), skin([(1, 0.5), (0, 0.5)]));
    assert!(same(
        &pulls(blended(a, b, 0.5)),
        &[(0, 0.75), (1, 0.25)],
        1e-6
    ));
    assert_eq!(blended(a, b, 0.0).weights, a.weights);
    assert!(same(&pulls(blended(a, b, 1.0)), &pulls(b), 1e-6));
}

#[test]
fn a_joint_is_weighed_where_its_child_begins_and_as_far_as_its_bones_are_long() {
    let mut pattern = body();
    pattern.rig.upper_arm = 0.3;
    pattern.rig.forearm = 0.2;
    pattern.rig.knee = [0.0, -0.1, 0.0];
    pattern.rig.ankle = [0.0, -0.2, 0.0];
    weighed(&pattern, |own| {
        let bones = [
            (Link::Elbow, Bone::Arm, Bone::Fore, 0.1),
            (Link::Knee, Bone::Leg, Bone::Shin, 0.055),
            (Link::Tip, Bone::Wing, Bone::Tip, 0.12),
        ];
        for (bend, (link, parent, child, half)) in own.joints.iter().zip(bones) {
            let [from, to] = [parent, child].map(|bone| own.field.frame(bone));
            let down = -(from.y_axis + to.y_axis).truncate().normalize();
            assert!(bend.link == link && close(bend.half, half), "{bend:?}");
            assert!(bend.at.distance(to.w_axis.truncate()) < 1e-6);
            assert!(bend.along.distance(down) < 1e-5, "{bend:?}");
        }
        assert!(close(own.unit(), own.field.unit) && own.unit() > 1.0);
    });
    pattern.rig.knee = [0.0, 0.4, 0.0];
    weighed(&pattern, |own| {
        let [_, knee, _] = &own.joints;
        assert!(close(knee.half, 0.11));
    });
}

#[test]
fn the_middle_of_each_part_follows_its_own_bone() {
    let mids = [
        (Bone::Hips, Vec3::Y * 0.1),
        (Bone::Head, Vec3::Y * 0.1),
        (Bone::Tail, Vec3::Z * -0.3),
        (Bone::Ear, Vec3::Y * 0.2),
        (Bone::Jaw, Vec3::Z * 0.2),
        (Bone::Fore, Vec3::Y * -0.22),
        (Bone::Foot, Vec3::Z * 0.15),
        (Bone::Tip, Vec3::Y * -0.2),
    ];
    weighed(&body(), |own| {
        for (bone, at) in mids {
            let p = own.field.frame(bone).transform_point3(at);
            for (right, p) in [(true, p + Vec3::X * 1e-4), (false, p.with_x(-p.x - 1e-4))] {
                let [first, ..] = own.skin(p).joints.map(usize::from);
                let wanted = (bone, right && bone.paired());
                assert_eq!(bone_of(first), Some(wanted), "{p}");
            }
        }
    });
}

#[test]
fn what_is_worn_on_no_limb_follows_the_body() {
    weighed(&body(), |own| {
        let paw = own.field.frame(Bone::Fore).transform_point3(Vec3::Y * -0.2);
        let hips = [(joint(Bone::Hips, false), 1.0)];
        let on = |worn: &[Bone]| pulls(own.skin_on(paw, worn));
        assert!(same(&on(&[Bone::Hips, Bone::Head]), &hips, 1e-6));
        assert!(same(&on(&[Bone::Arm]), &pulls(own.skin(paw)), 0.0));
    });
}

#[test]
fn a_limb_that_is_not_worn_is_as_good_as_not_there() {
    let whole = body();
    let armless = |piece: &Piece| piece.bone.whole() != Bone::Arm;
    let bare = Pattern {
        pieces: whole.pieces.iter().copied().filter(armless).collect(),
        ..whole.clone()
    };
    let field = |pattern| Field::new(pattern, &Frames::rest(pattern));
    let (both, alone) = (field(&whole), field(&bare));
    let both = Weigher::new(&both, &whole);
    let alone = Weigher::new(&alone, &bare);
    let wing = [Bone::Wing, Bone::Tip];
    let mut pulled = 0;
    for i in 0..1000_usize {
        let at = [i % 10, (i / 10) % 10, i / 100].map(|n| float(n) * 0.03);
        let p = Vec3::new(0.22, 0.6, -0.15) + Vec3::from(at);
        let own = both.skin_on(p, &wing);
        assert_eq!(own, alone.skin_on(p, &wing), "{p}");
        let nearer = both.field.part(Bone::Arm, p, 9.0) < both.field.part(Bone::Wing, p, 9.0) - 0.1;
        pulled += usize::from(nearer && pulls(own).len() > 1);
    }
    assert!(pulled > 0, "no wing pulled beside a nearer arm");
}

#[test]
fn a_joint_that_does_not_bend_here_takes_no_slot() {
    weighed(&body(), |own| {
        let arm = own.field.frame(Bone::Arm).transform_point3(Vec3::Y * -0.1);
        let last = Link::Shoulder.rung(true, RUNGS - 1);
        let wanted = [joint(Bone::Arm, true), last, 0, 0];
        assert_eq!(own.skin(arm).joints.map(usize::from), wanted);
    });
}
