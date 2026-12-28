use loom_render::{Mat4, Vec3};
use plush_loom::{
    Activity, BodyShape, Control, Expression, Face, Gaze, Look, PartSlot, Sides, activity_pose,
    frame_mat4,
};
use plushspec::PlushRigPose;

use crate::articulation::EXPRESSIONS;

fn idle() -> PlushRigPose {
    activity_pose(Activity::Idle, Expression::Neutral, 0.0)
}

fn facing(shape: &BodyShape, pose: &PlushRigPose) -> (Vec3, Vec3) {
    let head = frame_mat4(&shape.rig.skeleton(pose, 0.0, 0.0).head);
    (head.w_axis.truncate(), head.z_axis.truncate().normalize())
}

#[test]
fn a_face_at_rest_moves_nothing_and_a_set_face_names_what_it_moves() {
    assert_eq!(Face::default().moved().count(), 0);
    assert_eq!(Expression::Neutral.face(), Face::default());
    for expression in EXPRESSIONS.into_iter().skip(1) {
        assert!(expression.face().moved().count() > 1, "{expression:?}");
    }
    let sad: Vec<Control> = Expression::Sad.face().moved().collect();
    let all = [Control::Wide, Control::Raise, Control::Knit, Control::Smile];
    assert_eq!(sad, all);
}

#[test]
fn faces_blend_from_end_to_end_and_ignore_invalid_time() {
    let (sad, wide) = (Expression::Sad.face(), Expression::Surprised.face());
    assert_eq!(sad.toward(wide, f32::NAN), sad);
    assert_eq!(sad.toward(wide, -1.0), sad);
    let half = sad.toward(wide, 0.5);
    let middle = f32::midpoint(sad.smile.left, wide.smile.left);
    assert!((half.smile.left - middle).abs() < 1e-6);
    assert!((sad.toward(wide, 2.0).open - wide.open).abs() < 1e-6);
}

#[test]
fn a_blend_gives_back_either_end_whole_even_where_no_eye_is_drawn_to_a_point() {
    let looking = |at: Vec3, pull: f32| Expression::Sad.face().looking(Gaze { at, pull });
    let points = [Vec3::new(0.3, 0.1, 0.7), Vec3::new(2.0, -1.0, 3.0)];
    for (from, to) in [(0.0, 0.0), (0.0, 0.7), (0.7, 0.0), (0.3, 0.7)] {
        let from = looking(points[0], from);
        let to = Face {
            smile: Sides::both(0.7),
            ..looking(points[1], to)
        };
        for t in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(from.toward(to, t), from, "{t}");
        }
        for t in [1.0, 2.0] {
            assert_eq!(from.toward(to, t), to, "{t}");
        }
    }
}

#[test]
fn a_gaze_comes_and_goes_without_passing_another_point() {
    let point = Vec3::new(2.0, 1.0, 3.0);
    let there = Gaze::at(point, &Mat4::IDENTITY);
    let ahead = Face::default();
    for t in [0.01, 0.4, 1.0] {
        for face in [
            ahead.toward(ahead.looking(there), t),
            ahead.looking(there).toward(ahead, 1.0 - t),
        ] {
            assert!(face.gaze.at.distance(point) < 1e-5);
            assert!((face.gaze.pull - t).abs() < 1e-5);
        }
    }
    let place = Mat4::from_translation(Vec3::new(4.0, 0.0, -2.0)) * Mat4::from_rotation_y(1.2);
    let own = Gaze::at(place.transform_point3(point), &place);
    assert!(own.at.distance(point) < 1e-5);
    assert_eq!(Gaze::at(point, &Mat4::ZERO), Gaze::default());
    assert_eq!(Gaze::at(Vec3::NAN, &place), Gaze::default());
}

#[test]
fn a_head_that_follows_faces_the_point_on_any_pose() {
    let shape = BodyShape::standard();
    let mut leaning = idle();
    (leaning.lean, leaning.roll, leaning.head) = (14.0, -6.0, [8.0, 20.0, 5.0]);
    for base in [idle(), leaning] {
        for point in [
            Vec3::new(1.5, 1.4, 2.0),
            Vec3::new(-2.0, 2.0, 2.5),
            Vec3::new(0.2, 0.6, 3.0),
        ] {
            let gaze = Gaze::at(point, &Mat4::IDENTITY);
            assert_eq!(gaze.followed(&shape.rig, &base, 0.0), base);
            let (from, ahead) = facing(&shape, &gaze.followed(&shape.rig, &base, 1.0));
            let off = ahead.angle_between(point - from).to_degrees();
            assert!(off < 1.0, "{point}: {off} degrees off");
            let part = facing(&shape, &gaze.followed(&shape.rig, &base, 0.5)).1;
            assert!(part.angle_between(point - from).to_degrees() > 2.0);
        }
    }
}

#[test]
fn a_head_follows_a_point_round_the_figure_without_a_jump() {
    let shape = BodyShape::standard();
    let turned = |i: u16| {
        let turn = f32::from(i) / 720.0 * std::f32::consts::TAU;
        let point = Vec3::new(turn.sin() * 2.0, 2.2, turn.cos() * 2.0);
        let gaze = Gaze::at(point, &Mat4::IDENTITY);
        gaze.followed(&shape.rig, &idle(), 1.0).head
    };
    let mut most = 0.0_f32;
    for i in 0..720 {
        let (was, now) = (turned(i), turned(i + 1));
        for (a, b) in was.iter().zip(now) {
            assert!((a - b).abs() < 1.5, "a jump at {i}");
        }
        most = most.max(now[1].abs());
    }
    assert!((40.0..62.0).contains(&most), "{most} degrees");
    let lost = Gaze {
        at: Vec3::NAN,
        pull: 1.0,
    };
    assert_eq!(lost.followed(&shape.rig, &idle(), 1.0), idle());
}

#[test]
fn a_head_does_not_snap_as_a_blend_takes_the_point_through_it() {
    let shape = BodyShape::standard();
    let neck = facing(&shape, &idle()).0;
    let near = Vec3::new(0.0, 0.004, 0.003);
    for (way, miss) in [
        (Vec3::X, Vec3::ZERO),
        (Vec3::X, near),
        (Vec3::Y, near),
        (Vec3::Z, near),
        (Vec3::new(1.0, 0.6, 0.8), Vec3::ZERO),
    ] {
        let looking = |side: f32| {
            let at = neck + way * side + miss;
            Face::default().looking(Gaze { at, pull: 1.0 })
        };
        let (from, to) = (looking(-2.0), looking(2.0));
        let head = |i: u16| {
            let gaze = from.toward(to, f32::from(i) / 4000.0).gaze;
            Vec3::from(gaze.followed(&shape.rig, &idle(), 1.0).head)
        };
        for i in 0..4000 {
            let jump = head(i).distance(head(i + 1));
            assert!(jump < 1.0, "{way}, {miss}: {jump} degrees at {i}");
        }
        let far = head(0).distance(head(4000));
        assert!(way.x < 1.0 || far > 90.0, "{way}: only {far} degrees");
    }
}

#[test]
fn a_head_set_at_the_hips_eases_through_a_near_point_too() {
    let standard = BodyShape::standard().rig;
    for (head, size) in [(0.0, 1.0), (1e-4, 1.0), (0.0, 0.1), (0.0, 10.0)] {
        let grown = |offset: [f32; 3]| offset.map(|part| part * size);
        let mut rig = standard.clone();
        rig.head = [0.0, head, 0.0];
        (rig.hips, rig.shoulder) = (grown(rig.hips), grown(rig.shoulder));
        (rig.hip_joint, rig.knee) = (grown(rig.hip_joint), grown(rig.knee));
        rig.ankle = grown(rig.ankle);
        (rig.upper_arm, rig.forearm) = (rig.upper_arm * size, rig.forearm * size);
        let neck = frame_mat4(&rig.skeleton(&idle(), 0.0, 0.0).head);
        let neck = neck.w_axis.truncate();
        let turned = |x: f32| {
            let at = neck + Vec3::X * (x * size);
            Vec3::from(Gaze { at, pull: 1.0 }.followed(&rig, &idle(), 1.0).head)
        };
        let still = Vec3::from(idle().head);
        for x in [-1e-5, 0.0, 1e-5] {
            let off = turned(x).distance(still);
            assert!(off < 1.0, "{head} {size}: {off} degrees at {x}");
        }
        for i in -2000..2000_i16 {
            let [was, now] = [i, i + 1].map(|i| turned(f32::from(i) / 1000.0));
            let jump = was.distance(now);
            assert!(jump < 1.0, "{head} {size}: {jump} degrees at {i}");
        }
        assert!(turned(2.0).y - turned(-2.0).y > 90.0, "{head} {size}");
    }
    let mut none = standard;
    (none.hips, none.head, none.shoulder) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    (none.hip_joint, none.knee, none.ankle) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    (none.upper_arm, none.forearm) = (0.0, 0.0);
    let at = frame_mat4(&none.skeleton(&idle(), 0.0, 0.0).head).w_axis;
    let gaze = Gaze {
        at: at.truncate() + Vec3::X * 1e-5,
        pull: 1.0,
    };
    let off = Vec3::from(gaze.followed(&none, &idle(), 1.0).head);
    assert!(off.distance(Vec3::from(idle().head)) < 1.0, "{off}");
}

#[test]
fn a_part_based_figure_blinks_and_lifts_a_brow_on_one_side() {
    let shape = BodyShape::standard();
    let sizes = |face: Face, slot| {
        let look = Look {
            face,
            ..Look::default()
        };
        let parts = shape.articulate(&idle(), &look).parts;
        let own = parts.into_iter().filter(|part| part.slot == slot);
        own.map(|part| (part.size, part.local)).collect::<Vec<_>>()
    };
    let one = |value: f32| Sides {
        left: 0.0,
        right: value,
    };
    let wink = Face {
        blink: one(1.0),
        ..Face::default()
    };
    let lift = Face {
        raise: one(0.5),
        ..Face::default()
    };
    for (face, slot) in [(wink, PartSlot::Eye), (lift, PartSlot::Brow)] {
        let (rest, now) = (sizes(Face::default(), slot), sizes(face, slot));
        assert_eq!(rest.first(), now.first(), "{slot:?}");
        assert_ne!(rest.last(), now.last(), "{slot:?}");
    }
}

#[test]
fn a_part_based_brow_scowls_and_worries_opposite_ways_on_its_own_side() {
    let (shape, pose) = (BodyShape::standard(), idle());
    let head = frame_mat4(&shape.rig.skeleton(&pose, 0.0, 0.0).head).inverse();
    let inner_rise = |knit: Sides| {
        let face = Face {
            knit,
            ..Face::default()
        };
        let look = Look {
            face,
            ..Look::default()
        };
        let parts = shape.articulate(&pose, &look).parts;
        let brows = parts.iter().filter(|part| part.slot == PartSlot::Brow);
        let rise = brows.map(|part| {
            let own = head * part.local;
            -own.w_axis.x.signum() * own.x_axis.y
        });
        rise.collect::<Vec<_>>()
    };
    let still = |rise: f32| rise.abs() < 1e-6;
    for (knit, way) in [(1.0, -1.0), (0.4, -1.0), (-0.4, 1.0), (-1.0, 1.0)] {
        let acts = |rise: f32| rise * way > 0.2;
        let (left, right) = (0.0, knit);
        let on_right = inner_rise(Sides { left, right });
        assert!(
            matches!(on_right[..], [rest, own] if acts(own) && still(rest)),
            "right {knit}: {on_right:?}"
        );
        let (left, right) = (knit, 0.0);
        let on_left = inner_rise(Sides { left, right });
        assert!(
            matches!(on_left[..], [own, rest] if acts(own) && still(rest)),
            "left {knit}: {on_left:?}"
        );
    }
}
