use loom_render::{Mat4, Vec3};
use plush_loom::{
    Activity, ArticulatedFrame, Expression, Idle, PartSlot, activity_pose, articulate, standard_rig,
};
use plushspec::PlushRigPose;

pub const ACTIVITIES: [Activity; 7] = [
    Activity::Idle,
    Activity::Walk,
    Activity::Carry,
    Activity::Work,
    Activity::Celebrate,
    Activity::Rest,
    Activity::Sleep,
];
pub const EXPRESSIONS: [Expression; 10] = [
    Expression::Neutral,
    Expression::Focused,
    Expression::Happy,
    Expression::Alert,
    Expression::Tired,
    Expression::Strain,
    Expression::Sleepy,
    Expression::Sad,
    Expression::Angry,
    Expression::Surprised,
];
pub fn still(blink: f32) -> Idle {
    Idle {
        blink,
        ..Idle::default()
    }
}

pub fn frame(activity: Activity, expression: Expression, blink: f32) -> ArticulatedFrame {
    let pose = activity_pose(activity, expression, 0.7);
    articulate(&standard_rig(), &pose, expression, still(blink), 0.02)
}

pub fn centre(m: Mat4) -> Vec3 {
    m.transform_point3(Vec3::ZERO)
}

fn slots(frame: &ArticulatedFrame, slot: PartSlot) -> Vec<(Vec3, Vec3)> {
    let of = frame.parts.iter().filter(|p| p.slot == slot);
    of.map(|p| (centre(p.local), p.size)).collect()
}

fn first(frame: &ArticulatedFrame, slot: PartSlot) -> (Vec3, Vec3) {
    let none = (Vec3::NAN, Vec3::NAN);
    slots(frame, slot).first().copied().unwrap_or(none)
}

#[test]
fn the_standing_silhouette_is_whole_and_mirrored() {
    let frame = frame(Activity::Idle, Expression::Neutral, 0.0);
    for slot in [PartSlot::Torso, PartSlot::Head, PartSlot::Tail] {
        assert_eq!(slots(&frame, slot).len(), 1, "{slot:?}");
    }
    let pairs = [
        PartSlot::EarOuter,
        PartSlot::Eye,
        PartSlot::Arm,
        PartSlot::Paw,
    ];
    for slot in pairs.into_iter().chain([PartSlot::Leg, PartSlot::Foot]) {
        match slots(&frame, slot).as_slice() {
            [(l, _), (r, _)] => assert!(l.x * r.x < 0.0, "{slot:?} on one side"),
            other => assert_eq!(other.len(), 2, "{slot:?} is not a pair"),
        }
    }
    let (feet, head) = (
        slots(&frame, PartSlot::Foot),
        first(&frame, PartSlot::Head).0,
    );
    assert!(feet.iter().all(|(at, _)| at.y < 0.3) && head.y > 1.0);
    assert!(frame.head_top.y > head.y);
    assert_eq!(slots(&frame, PartSlot::Mouth), []);
}

fn eye_height(expression: Expression, blink: f32) -> f32 {
    let face = frame(Activity::Idle, expression, blink);
    assert_eq!(slots(&face, PartSlot::Eye).len(), 2);
    first(&face, PartSlot::Eye).1.y
}

#[test]
fn eyes_follow_the_expression_and_the_blink() {
    let open = eye_height(Expression::Neutral, 0.0);
    assert!(eye_height(Expression::Alert, 0.0) > open);
    assert!(eye_height(Expression::Sleepy, 0.0) < eye_height(Expression::Focused, 0.0));
    assert!(eye_height(Expression::Neutral, 0.5) < open);
    for expression in EXPRESSIONS {
        let shut = eye_height(expression, 1.0);
        assert!(shut > 0.0 && shut <= eye_height(expression, 0.0));
        let face = frame(Activity::Idle, expression, 0.0);
        assert_eq!(
            slots(&face, PartSlot::Mouth).len(),
            usize::from(expression.face().open > 0.0)
        );
    }
}

#[test]
fn sockets_ride_their_bones() {
    let rig = standard_rig();
    let mut pose = activity_pose(Activity::Idle, Expression::Neutral, 0.0);
    let at = |pose: &PlushRigPose| articulate(&rig, pose, Expression::Neutral, still(0.0), 0.0);
    let rest = at(&pose);
    let head = first(&rest, PartSlot::Head).0;
    assert!(centre(rest.hat_socket).y > head.y);
    assert!(centre(rest.carry_socket).z > 0.3);
    pose.arm_r = [-90.0, 0.0];
    let raised = at(&pose);
    assert!(centre(raised.tool_socket).distance(centre(rest.tool_socket)) > 0.1);
    assert_eq!(raised.hat_socket, rest.hat_socket);
    assert_eq!(raised.carry_socket, rest.carry_socket);
}
