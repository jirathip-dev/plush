use loom_render::Vec3;
use plush_loom::frame_mat4;
use plush_sewn::toy::{Stride, airborne, swimming};
use plushspec::PlushRigPose;

use super::idle;
use crate::toys;

fn shoes(pattern: &plush_sewn::Pattern, pose: &PlushRigPose) -> [Vec3; 2] {
    let shoes = pattern.rig.skeleton(pose, 0.0, 0.0).shoe;
    shoes.map(|shoe| frame_mat4(&shoe).w_axis.truncate())
}

#[test]
fn a_run_leaves_the_ground_and_never_slides_on_it() {
    for (name, pattern) in toys::all() {
        let stride = Stride::of(&pattern);
        let feet = |distance: f32| {
            let pose = stride.run(&idle(), distance, 1.0);
            shoes(&pattern, &pose).map(|shoe| shoe + Vec3::Z * distance)
        };
        let low = shoes(&pattern, &idle()).map(|shoe| shoe.y);
        let near = 0.002 * stride.step;
        let tick = stride.leap() * 0.01;
        let (mut flying, mut still) = (0_u16, 0_u16);
        for i in 0..200_u16 {
            let (now, next) = (feet(f32::from(i) * tick), feet(f32::from(i + 1) * tick));
            let mut down = 0_u16;
            for ((a, b), low) in now.iter().zip(&next).zip(low) {
                assert!(
                    a.y > low - 0.02 * stride.step,
                    "{name}: under the ground at {i}"
                );
                if a.y < low + near && b.y < low + near {
                    down += 1;
                    let slip = a.distance(*b);
                    assert!(slip < tick * 0.35, "{name}: a foot slips {slip} at {i}");
                }
            }
            flying += u16::from(down == 0);
            still += down;
        }
        assert!(flying > 40 && still > 50, "{name}: {flying} {still}");
    }
}

#[test]
fn moves_blend_in_from_the_pose_under_them() {
    for (name, pattern) in toys::all() {
        let (shape, base, stride) = (pattern.shape(), idle(), Stride::of(&pattern));
        assert_eq!(stride.run(&base, 0.4, 0.0), base, "{name}");
        assert_eq!(airborne(&shape, &base, 1.0, 0.0), base, "{name}");
        assert_eq!(swimming(&shape, &base, [0.3, 1.0], 0.0), base, "{name}");
        let slight = airborne(&shape, &base, 1.0, 0.01);
        assert!((slight.lean - base.lean).abs() < 0.1, "{name}");
    }
}

#[test]
fn a_jump_tucks_the_feet_and_a_fall_opens_the_arms() {
    for (name, pattern) in toys::all() {
        let (shape, base) = (pattern.shape(), idle());
        let [rest, _] = shoes(&pattern, &base);
        let [top, _] = shoes(&pattern, &airborne(&shape, &base, 0.0, 1.0));
        assert!(top.y > rest.y + 0.03, "{name}: {top} {rest}");
        let (up, down) = (
            airborne(&shape, &base, 1.0, 1.0),
            airborne(&shape, &base, -1.0, 1.0),
        );
        assert!(down.arm_r[1] > up.arm_r[1] + 20.0, "{name}");
        assert!(down.arm_l[1] < up.arm_l[1] - 20.0, "{name}");
    }
}

#[test]
fn broken_numbers_give_a_whole_pose() {
    for (name, pattern) in toys::all() {
        let (shape, base, stride) = (pattern.shape(), idle(), Stride::of(&pattern));
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e38, f32::MAX] {
            let poses = [
                stride.pose(&base, bad, 1.0),
                stride.run(&base, bad, 1.0),
                stride.run(&base, 0.2, bad),
                airborne(&shape, &base, bad, 1.0),
                swimming(&shape, &base, [bad, bad], 1.0),
            ];
            for pose in poses {
                let all = shoes(&pattern, &pose);
                assert!(all.iter().all(|shoe| shoe.is_finite()), "{name} {bad}");
                let [left, right] = [pose.arm_l, pose.arm_r];
                let turns = [pose.lean, pose.tail, pose.elbow_l, pose.elbow_r];
                let mut turns = turns.iter().chain(&left).chain(&right);
                assert!(turns.all(|turn| turn.is_finite()), "{name} {bad}");
            }
        }
    }
}

#[test]
fn a_running_body_is_highest_between_steps_and_lowest_over_a_foot() {
    for (name, pattern) in toys::all() {
        let stride = Stride::of(&pattern);
        for amount in [0.3, 1.0] {
            let high = |phase: f32| {
                let pose = stride.run(&idle(), phase * 2.0 * stride.leap(), amount);
                pose.y / stride.step
            };
            let [left, right] = Stride::run_marks().map(|mark| mark.at);
            for (land, lift) in [(left, 1.0), (right, 0.5)] {
                let (flight, stance) = (high(land - 0.08), high(f32::midpoint(land, lift)));
                let landing = high(land);
                assert!(flight > landing + 0.02 * amount, "{name} {land}");
                assert!(landing > stance + 0.05 * amount, "{name} {land}");
                for i in 0..50_u16 {
                    let now = high(land + f32::from(i) * 0.01);
                    let within = stance - 1e-4..=flight + 1e-4;
                    assert!(within.contains(&now), "{name} {land} {i}: {now}");
                }
            }
        }
    }
}

#[test]
fn a_running_foot_lands_on_its_mark_and_stays_down_until_it_lifts() {
    for (name, pattern) in toys::all() {
        let stride = Stride::of(&pattern);
        let low = shoes(&pattern, &idle()).map(|shoe| shoe.y);
        let [left, right] = Stride::run_marks().map(|mark| mark.at);
        for (foot, land, lift) in [(0, left, 1.0), (1, right, 0.5)] {
            let off = |phase: f32| {
                let pose = stride.run(&idle(), phase * 2.0 * stride.leap(), 1.0);
                let ground = low.get(foot).copied().unwrap_or(f32::NAN);
                let shoe = shoes(&pattern, &pose).get(foot).map(|shoe| shoe.y);
                shoe.map_or(f32::NAN, |y| (y - ground) / stride.step)
            };
            for i in 1..34_u16 {
                let now = off(land + f32::from(i) * 0.01);
                assert!(now.abs() < 0.005, "{name} {foot}: {now} up at {i}");
            }
            for phase in [land - 0.02, lift + 0.02] {
                assert!(off(phase) > 0.02, "{name} {foot}: down at {phase}");
            }
        }
    }
}

#[test]
fn a_running_foot_does_not_jump_as_it_lands_or_lifts() {
    const BY: f32 = 1e-4;
    for (name, pattern) in toys::all() {
        let stride = Stride::of(&pattern);
        let cycle = 2.0 * stride.leap();
        let [left, right] = Stride::run_marks().map(|mark| mark.at);
        for amount in [0.3, 1.0] {
            let feet = |phase: f32| {
                let pose = stride.run(&idle(), phase * cycle, amount);
                shoes(&pattern, &pose).map(|shoe| shoe + Vec3::Z * phase * cycle)
            };
            for (foot, at) in [(0, left), (0, 1.0), (1, right), (1, 0.5)] {
                let [was, now] = [at - BY, at + BY].map(|phase| feet(phase).get(foot).copied());
                let jump = was
                    .zip(now)
                    .map_or(f32::NAN, |(was, now)| was.distance(now));
                let jump = jump / stride.step;
                assert!(jump < 0.003, "{name} {foot} at {at} by {amount}: {jump}");
            }
        }
    }
}
