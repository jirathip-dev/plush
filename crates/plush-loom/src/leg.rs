use std::f32::consts::{PI, TAU};

use loom_render::Vec3;

pub(crate) fn reach(thigh: Vec3, shin: Vec3, aim: Vec3, bend: f32) -> [f32; 3] {
    let along = thigh.y * shin.y + thigh.z * shin.z;
    let across = thigh.z * shin.y - thigh.y * shin.z;
    let radius = along.hypot(across);
    let want = (aim.length_squared() - thigh.length_squared() - shin.length_squared()) * 0.5
        - thigh.x * shin.x;
    let fold = if radius > 0.0 {
        (want / radius).clamp(-1.0, 1.0).acos()
    } else {
        0.0
    };
    let knee = straight(thigh, shin) + fold.copysign(bend);
    let end = end(thigh, shin, knee);
    let side = end.x.hypot(end.y);
    let roll = if side > 0.0 {
        near(-(aim.x / side).clamp(-1.0, 1.0).acos() - end.y.atan2(end.x))
    } else {
        0.0
    };
    let down = roll.sin() * end.x + roll.cos() * end.y;
    let pitch = near(aim.z.atan2(aim.y) - end.z.atan2(down));
    [pitch, roll, knee]
}

pub(crate) fn straight(thigh: Vec3, shin: Vec3) -> f32 {
    let along = thigh.y * shin.y + thigh.z * shin.z;
    let across = thigh.z * shin.y - thigh.y * shin.z;
    across.atan2(along)
}

fn end(thigh: Vec3, shin: Vec3, knee: f32) -> Vec3 {
    let (s, c) = knee.sin_cos();
    thigh + Vec3::new(shin.x, shin.y * c - shin.z * s, shin.y * s + shin.z * c)
}

fn near(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_render::Mat4;

    #[test]
    fn a_reachable_aim_is_met_from_either_knee_side() {
        let (thigh, shin) = (Vec3::new(0.0, -0.18, 0.02), Vec3::new(0.0, -0.16, 0.0));
        for aim in [
            Vec3::new(0.0, -0.33, 0.01),
            Vec3::new(0.05, -0.25, 0.12),
            Vec3::new(-0.08, -0.2, -0.1),
        ] {
            for bend in [1.0, -1.0] {
                let [pitch, roll, knee] = reach(thigh, shin, aim, bend);
                let leg = Mat4::from_rotation_x(pitch) * Mat4::from_rotation_z(roll);
                let met = leg.transform_point3(end(thigh, shin, knee));
                assert!(met.distance(aim) < 1e-4, "{met} for {aim}");
            }
        }
        let far = reach(thigh, shin, Vec3::NEG_Y * 9.0, 1.0);
        assert!(far.iter().all(|a| a.is_finite()));
    }
}
