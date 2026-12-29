use super::*;
use proptest::prelude::*;

pub(crate) fn pose() -> impl Strategy<Value = PlushRigPose> {
    let part = -120.0_f32..120.0;
    let two = prop::array::uniform2(part.clone());
    let body = (-1.0_f32..1.0, part.clone(), part.clone(), part.clone());
    let head = prop::array::uniform3(part.clone());
    let limbs = prop::array::uniform4(two);
    let joints = prop::array::uniform7(part);
    (body, head, limbs, joints).prop_map(|((y, view, lean, roll), head, limbs, joints)| {
        let [arm_l, arm_r, leg_l, leg_r] = limbs;
        let [ankle_l, ankle_r, tail, elbow_l, elbow_r, knee_l, knee_r] = joints;
        PlushRigPose {
            y,
            view,
            lean,
            roll,
            head,
            arm_l,
            arm_r,
            leg_l,
            leg_r,
            ankle_l,
            ankle_r,
            tail,
            elbow_l,
            elbow_r,
            knee_l,
            knee_r,
            ..PlushRigPose::default()
        }
    })
}

pub(crate) fn look() -> impl Strategy<Value = Look> {
    let one = prop_oneof![-2.0_f32..2.0, any::<f32>()];
    prop::array::uniform5(one).prop_map(|[breath, sway, ear_bounce, wing_spread, open]| {
        let mut look = Look {
            idle: Idle {
                breath,
                sway,
                ..Idle::default()
            },
            ear_bounce,
            wing_spread,
            ..Look::default()
        };
        look.face.open = open;
        look
    })
}
