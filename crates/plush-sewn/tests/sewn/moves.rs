use loom_render::Vec3;
use plush_loom::{frame_mat4, marks_crossed};
use plush_sewn::toy::{Stride, airborne, swimming};
use plushspec::PlushRigPose;

use super::idle;
use crate::toys;

fn shoes(pattern: &plush_sewn::Pattern, pose: &PlushRigPose) -> [Vec3; 2] {
    let shoes = pattern.rig.skeleton(pose, 0.0, 0.0).shoe;
    shoes.map(|shoe| frame_mat4(&shoe).w_axis.truncate())
}

#[test]
fn a_foot_lands_on_its_mark_and_stays_put_until_it_lifts_either_way() {
    for (name, pattern) in toys::all() {
        let (stride, low) = (Stride::of(&pattern), shoes(&pattern, &idle()));
        for (n, runs) in [false, true, false, true].into_iter().enumerate() {
            let step = if runs { stride.leap() } else { stride.step };
            let marks = if runs {
                Stride::run_marks()
            } else {
                Stride::marks()
            };
            let feet = |gone: f32| {
                let [walk, run] = [!runs, runs].map(|on| f32::from(u8::from(on)));
                let pose = stride.run(&stride.pose(&idle(), gone, walk), gone, run);
                let [left, right] = shoes(&pattern, &pose);
                [left - low[0], right - low[1]].map(|shoe| (shoe + Vec3::Z * gone) / stride.step)
            };
            let tick = if n < 2 { 0.01 } else { -0.01 };
            let (mut none, mut still) = (0_u16, 0_u16);
            for i in 0..400_u16 {
                let way = [i, i + 1].map(|i| step * (0.0137 + tick * f32::from(i)));
                let [was, now] = way.map(feet);
                let (mut lands, mut down) = (false, 0_u16);
                for (was, now) in was.iter().zip(now) {
                    assert!(now.y > -0.02, "{name} {runs}: under the ground at {i}");
                    let on = [was.y, now.y].map(|high| high < 0.002);
                    lands |= on == [false, true];
                    let slip = was.distance(now);
                    let most = if on[0] && on[1] { 0.0035 } else { 0.04 };
                    assert!(
                        on == [false; 2] || on[0] != on[1] && !runs || slip < most,
                        "{name} {i}: {slip}"
                    );
                    down += u16::from(on == [true; 2]);
                }
                none += u16::from(down == 0);
                still += down;
                assert_eq!(stride.lands(way, runs), lands, "{name} {runs} {way:?}");
                let [from, to] = way.map(|gone| (gone / step * 0.5).rem_euclid(1.0));
                let marked = marks_crossed(&marks, from, to).count() > 0;
                assert!(tick < 0.0 || marked == lands, "{name} {runs} {way:?}");
            }
            let [most, least] = if runs { [240, 260] } else { [0, 460] };
            let fits = none <= most && still > least && (none > 80) == runs;
            assert!(fits, "{name} {runs}: {none} {still}");
        }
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
