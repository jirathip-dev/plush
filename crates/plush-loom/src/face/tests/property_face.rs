use std::f32::consts::TAU;

use loom_render::{Mat4, Vec3};
use plushspec::PlushRigPose;
use proptest::prelude::*;
use proptest::sample::select;

use crate::gesture::tests::any::{config, finite, point, pose, species};
use crate::{Face, Gaze, Sides, Species, frame_mat4};

fn numbers(face: &Face) -> Vec<f32> {
    let sides = [
        face.blink,
        face.wide,
        face.squint,
        face.raise,
        face.knit,
        face.smile,
    ];
    let sides = sides.into_iter().flat_map(|own| [own.left, own.right]);
    sides.chain([face.open, face.gaze.pull]).collect()
}

prop_compose! {
    fn face()(
        own in prop::array::uniform6(prop::array::uniform2(-1.0_f32..1.0)),
        [open, pull] in prop::array::uniform2(0.0_f32..1.0),
        looks in any::<bool>(),
        at in point(3.0),
    ) -> Face {
        let [blink, wide, squint, raise, knit, smile] = own.map(|[left, right]| Sides { left, right });
        let gaze = Gaze { at, pull: if looks { pull } else { 0.0 } };
        Face { gaze, blink, wide, squint, raise, knit, open, smile }
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_face_goes_straight_to_another_and_is_either_end_whole(
        [from, to] in prop::array::uniform2(face()),
        t in 0.0001_f32..1.0,
        beyond in finite(),
    ) {
        let now = numbers(&from.toward(to, t));
        for (now, (from, to)) in now.iter().zip(numbers(&from).iter().zip(numbers(&to))) {
            prop_assert!((now - from - (to - from) * t).abs() < 1e-5, "{now} of {from} to {to}");
        }
        prop_assert_eq!((from.toward(to, 0.0), from.toward(to, 1.0)), (from, to));
        let past = from.toward(to, beyond);
        let end = if beyond < 0.0 { from } else { to };
        prop_assert!((0.0..1.0).contains(&beyond) || past == end);
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            prop_assert_eq!(from.toward(to, bad), from);
        }
        let ahead = Face::default();
        for face in [ahead.toward(to, t), to.toward(ahead, 1.0 - t)] {
            prop_assert!(face.gaze.pull <= 0.0 || face.gaze.at.distance(to.gaze.at) < 1e-4);
        }
    }

    #[test]
    fn a_head_that_follows_faces_the_point_wherever_the_figure_stands(
        own in species(),
        mut base in pose(),
        [lean, roll, tilt] in prop::array::uniform3(-15.0_f32..15.0),
        yaw in -0.9_f32..0.9,
        up in -0.4_f32..0.4,
        far in 1.5_f32..4.0,
        turn in -3.0_f32..3.0,
        stands in point(5.0),
    ) {
        (base.lean, base.roll, base.lie.0) = (lean, roll, false);
        base.head = [0.0, 0.0, tilt];
        let rig = own.shape().rig;
        let level = PlushRigPose { head: [0.0; 3], ..base.clone() };
        let neck = frame_mat4(&rig.skeleton(&level, 0.0, 0.0).head);
        let way = Vec3::new(yaw.sin() * up.cos(), up.sin(), yaw.cos() * up.cos());
        let point = neck.transform_point3(way * far);
        let place = Mat4::from_translation(stands) * Mat4::from_rotation_y(turn);
        let gaze = Gaze::at(place.transform_point3(point), &place);
        prop_assert!(gaze.at.distance(point) < 1e-4);
        prop_assert_eq!(gaze.followed(&rig, &base, 0.0), base.clone());
        let [half, whole] = [0.5, 1.0].map(|amount| gaze.followed(&rig, &base, amount));
        prop_assert!((half.head[1] - whole.head[1] * 0.5).abs() < 1e-3);
        let head = frame_mat4(&rig.skeleton(&whole, 0.0, 0.0).head);
        let off = head.z_axis.truncate().angle_between(point - head.w_axis.truncate());
        prop_assert!(off.to_degrees() < 1.0, "{} degrees off", off.to_degrees());
        prop_assert_eq!(Gaze::at(Vec3::NAN, &place), Gaze::default());
        prop_assert_eq!(Gaze::at(point, &Mat4::ZERO), Gaze::default());
    }

    #[test]
    fn a_head_never_snaps_as_a_point_moves_by_or_through_it(
        size in select(vec![0.0_f32, 0.1, 1.0, 10.0]),
        neck in select(vec![0.0_f32, 1e-4, 0.58]),
        way in point(1.0),
        miss in prop_oneof![Just(Vec3::ZERO), point(0.005), point(0.5)],
        [round, high] in prop::array::uniform2(1.0_f32..3.0),
    ) {
        let mut rig = Species::Standard.shape().rig;
        rig.head = [0.0, neck * size, 0.0];
        for bone in [&mut rig.hips, &mut rig.shoulder, &mut rig.hip_joint, &mut rig.knee, &mut rig.ankle] {
            *bone = bone.map(|own| own * size);
        }
        (rig.upper_arm, rig.forearm) = (rig.upper_arm * size, rig.forearm * size);
        let unit = if size > 0.0 { size } else { 1.0 };
        let base = PlushRigPose::default();
        let from = frame_mat4(&rig.skeleton(&base, 0.0, 0.0).head).w_axis.truncate();
        let head = |gaze: Gaze| Vec3::from(gaze.followed(&rig, &base, 1.0).head);
        let still = Vec3::from(base.head);
        let looking = |at: Vec3| {
            let at = from + at * unit;
            Face::default().looking(Gaze { at, pull: 1.0 })
        };
        let way = way.normalize_or(Vec3::X);
        let ends = [looking(miss - way), looking(miss + way)];
        let through = |n: u16| head(ends[0].toward(ends[1], f32::from(n) / 2000.0).gaze);
        let about = |n: u16| {
            let (sin, cos) = (f32::from(n) / 720.0 * TAU).sin_cos();
            head(looking(Vec3::new(sin * round, high - 2.0, cos * round)).gaze)
        };
        for n in 0..2000 {
            let jump = through(n).distance(through(n + 1));
            prop_assert!(jump < 2.0, "{jump} degrees at {n}");
        }
        for n in 0..720 {
            let (was, now) = (about(n), about(n + 1));
            prop_assert!((was - now).abs().max_element() < 1.5 && now.y.abs() < 62.0, "{was} to {now}");
        }
        prop_assert!(about(120).y - about(600).y > 60.0);
        prop_assert!(head(looking(way * 1e-5).gaze).distance(still) < 1.0);
        prop_assert_eq!(head(looking(Vec3::NAN).gaze), still);
    }
}
