use loom_render::{Mat4, Vec3};
use plush_loom::{
    Activity, ArticulatedFrame, Expression, Idle, PartSlot, activity_pose, articulate, standard_rig,
};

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

fn sizes(frame: &ArticulatedFrame, slot: PartSlot) -> Vec<Vec3> {
    let of = frame.parts.iter().filter(|p| p.slot == slot);
    of.map(|p| p.size).collect()
}

fn eye_height(expression: Expression, blink: f32) -> f32 {
    let face = frame(Activity::Idle, expression, blink);
    let eyes = sizes(&face, PartSlot::Eye);
    assert_eq!(eyes.len(), 2);
    eyes.first().map_or(f32::NAN, |size| size.y)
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
            sizes(&face, PartSlot::Mouth).len(),
            usize::from(expression.face().open > 0.0)
        );
    }
}
