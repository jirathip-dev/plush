use super::*;
use crate::form::joints::Frames;
use crate::pattern::Build;
use crate::stuff::Fabric;

#[cfg(not(target_family = "wasm"))]
mod property_tape;
mod sizes;

const ROUND: f32 = 0.05;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

fn body(build: Build) -> Pattern {
    build.pattern(Fabric::VELVET.dyed([0.5; 3]))
}

fn field(pattern: &Pattern) -> Field {
    Field::new(pattern, &Frames::rest(pattern))
}

fn beads() -> Pattern {
    let bead = |bone| Piece::ball(bone, Vec3::ZERO, Vec3::splat(2.0 * ROUND));
    let pieces = Bone::ALL.map(bead).to_vec();
    let far = Piece::ball(Bone::Hips, Vec3::Y * 3.0, Vec3::ONE);
    let pattern = Pattern {
        pieces,
        ear: Vec3::new(0.3, 0.3, 0.0),
        ..body(Build::default())
    };
    pattern.with([far.loose(Fabric::FELT.dyed([0.5; 3]))])
}

struct Beads {
    field: Field,
    tape: Tape,
}

impl Beads {
    fn new() -> Self {
        let pattern = beads();
        let field = field(&pattern);
        let tape = Tape {
            slim: 0.8,
            arm: Mat4::from_translation(Vec3::NEG_Y),
            reach: 0.5,
            ..Tape::new(&pattern, &field)
        };
        Self { field, tape }
    }

    fn fit(&self) -> Fit<'_> {
        Fit {
            field: &self.field,
            tape: &self.tape,
        }
    }

    fn off(&self, p: Vec3, bones: &[Bone]) -> f32 {
        let off = |bone: &Bone| p.distance(self.field.frame(*bone).w_axis.truncate()) - ROUND;
        bones.iter().map(off).fold(f32::MAX, f32::min)
    }

    fn between(&self, a: Bone, b: Bone, t: f32) -> Vec3 {
        let [a, b] = [a, b].map(|bone| self.field.frame(bone).w_axis.truncate());
        a.lerp(b, t)
    }
}

#[test]
fn a_tape_measures_the_default_body_where_its_build_puts_it() {
    let pattern = body(Build::default());
    let field = field(&pattern);
    let tape = Tape::new(&pattern, &field);
    let bottom = 0.085 + 0.30 - 0.13 * 0.9;
    assert!(close(tape.waist, bottom + 0.39 - 0.78 * 0.14));
    assert!(close(tape.hip, 0.385));
    assert!(close(tape.ankle, 0.385 - 0.30 * 9_f32.to_radians().cos()));
    assert!(close(tape.reach, 0.44) && close(tape.unit, field.unit));
    for (own, bone) in [
        (tape.head, Bone::Head),
        (tape.arm, Bone::Arm),
        (tape.foot, Bone::Foot),
    ] {
        let own = own * field.frame(bone);
        assert!(own.abs_diff_eq(Mat4::IDENTITY, 1e-5), "{bone:?}");
    }
}

#[test]
fn a_fit_reads_how_far_each_part_is_and_leaves_out_what_is_loose() {
    let own = Beads::new();
    let (fit, unit) = (own.fit(), own.tape.unit);
    for bone in [
        Bone::Head,
        Bone::Jaw,
        Bone::Ear,
        Bone::Fore,
        Bone::Leg,
        Bone::Hips,
    ] {
        let p = own.between(bone, Bone::Arm, 0.2);
        let head = own.off(p, &[Bone::Head, Bone::Jaw]);
        assert!(close(fit.away(p, &[bone]), own.off(p, &[bone])));
        assert!(close(fit.off_head(p), head));
        assert!(close(fit.neck(p, 0.3), 0.3 * unit - head));
        assert!(close(
            fit.ears(p, 0.3),
            0.3 * unit - own.off(p, &[Bone::Ear])
        ));
        let arm = own.off(p, &[Bone::Arm, Bone::Fore]);
        let body = own.off(p, &[Bone::Hips, Bone::Leg]);
        assert!(close(fit.armward(p), body - arm));
    }
    let far = Vec3::Y * 3.5;
    assert!(fit.away(far, &[Bone::Hips]) > 1.0, "a loose piece was worn");
}

#[test]
fn cloth_thins_in_the_armpit_below_the_shoulder_alone() {
    let own = Beads::new();
    let (fit, unit) = (own.fit(), own.tape.unit);
    let near = |p: Vec3| {
        let off = own.off(p, &[Bone::Hips]) - own.off(p, &[Bone::Arm, Bone::Fore]);
        off.abs() / unit
    };
    let mut bent = 0;
    for t in (0..=40_u16).map(|i| f32::from(i) / 40.0) {
        let p = own.between(Bone::Hips, Bone::Arm, t);
        if t >= 1.0 {
            assert!(close(
                fit.pit(own.field.frame(Bone::Arm).w_axis.truncate()),
                1.0
            ));
            continue;
        }
        let share = ((near(p) - 0.04) / 0.16).clamp(0.0, 1.0);
        let wanted = 0.12 + 0.88 * share * share * (3.0 - 2.0 * share);
        assert!(close(fit.pit(p), wanted), "{t}");
        bent += usize::from(share > 0.0 && share < 1.0);
    }
    assert!(bent > 2, "no point lay in the soft part of the pit");
    let shoulder = own.between(Bone::Hips, Bone::Arm, 1.0);
    let mut soft = 0;
    for x in (0..=100_u16).map(|i| f32::from(i) * -0.01) {
        let p = shoulder + Vec3::X * x;
        assert!(close(fit.pit(p), 1.0), "{x}");
        soft += usize::from(near(p) < 0.1);
    }
    assert!(soft > 0, "no point level with the shoulder lay in the pit");
}

#[test]
fn cloth_is_cropped_towards_the_ears() {
    let own = Beads::new();
    let fit = own.fit();
    let mut bent = 0;
    for t in (0..=200_u16).map(|i| f32::from(i) / 200.0) {
        let p = own.between(Bone::Head, Bone::Ear, t);
        let off = own.off(p, &[Bone::Ear]) - own.off(p, &[Bone::Head, Bone::Jaw]);
        let share = ((off / own.tape.unit + 0.02) / 0.06).clamp(0.0, 1.0);
        let wanted = 0.42 + 0.58 * share * share * (3.0 - 2.0 * share);
        assert!(close(fit.cropped(p), wanted), "{t}");
        bent += usize::from(share > 0.0 && share < 1.0);
    }
    assert!(bent > 3, "no point lay between the ear and the head");
}

#[test]
fn a_sleeve_narrows_along_the_arm_and_at_its_end() {
    let own = Beads::new();
    let fit = own.fit();
    let arm = own.field.frame(Bone::Fore).w_axis.truncate();
    let down = |p: Vec3| (1.0 - p.y) / 0.5;
    assert!(close(fit.along_arm(arm), 1.0 - arm.y));
    assert!(close(fit.along_arm(arm.with_x(-arm.x)), 1.0 - arm.y));
    let side = Beads {
        tape: Tape {
            arm: Mat4::from_rotation_z(1.0),
            ..own.tape.clone()
        },
        field: own.field.clone(),
    };
    let twin = arm.with_x(-arm.x);
    assert!(close(side.fit().along_arm(twin), side.fit().along_arm(arm)));
    assert!(close(fit.snug(arm, 0.0), 0.8));
    assert!(close(fit.snug(arm, down(arm) + 0.4), 0.8));
    assert!(close(fit.snug(arm, down(arm) - 0.1), 0.8 * 0.6));
    assert!(close(fit.snug(arm, down(arm) + 0.15), 0.8 * 0.8));
    let hips = own.field.frame(Bone::Hips).w_axis.truncate();
    assert!(close(fit.snug(hips, 0.0), 1.0));
    let even = |t: f32| fit.armward(own.between(Bone::Hips, Bone::Fore, t)) / own.tape.unit;
    let mut bent = 0;
    for t in (0..=100_u16).map(|i| f32::from(i) / 100.0) {
        let p = own.between(Bone::Hips, Bone::Fore, t);
        let share = ((even(t) + 0.02) / 0.07).clamp(0.0, 1.0);
        let wanted = 1.0 - 0.2 * share * share * (3.0 - 2.0 * share);
        assert!(close(fit.snug(p, 0.0), wanted), "{t}");
        bent += usize::from(share > 0.0 && share < 1.0);
    }
    assert!(bent > 1, "no point lay between the arm and the body");
}

#[test]
fn nothing_is_snug_above_the_shoulder() {
    let own = Beads::new();
    let at = own.field.frame(Bone::Arm).w_axis.truncate();
    let snug = |high: f32| {
        let tape = Tape {
            arm: Mat4::from_translation(Vec3::NEG_Y * high),
            ..own.tape.clone()
        };
        let fit = Fit {
            field: &own.field,
            tape: &tape,
        };
        fit.snug(at, 0.0)
    };
    assert!(close(snug(at.y - 0.1), 1.0));
    assert!(
        close(snug(at.y), 1.0),
        "the shoulder itself is not narrowed"
    );
    assert!(close(snug(at.y + 0.1), 0.8));
}

#[test]
fn a_sole_is_the_bottom_of_the_foot_on_both_sides() {
    let mut pattern = body(Build::default());
    let foot = |piece: &&mut Piece| piece.bone == Bone::Foot;
    for piece in pattern.pieces.iter_mut().filter(foot) {
        piece.at.y = 0.03;
    }
    let field = field(&pattern);
    let tape = Tape::new(&pattern, &field);
    let fit = Fit {
        field: &field,
        tape: &tape,
    };
    let foot = tape.shape.foot;
    let sole = foot.at - Vec3::Y * foot.size.y * 0.5;
    for up in [0.0, 0.07] {
        let p = field
            .frame(Bone::Foot)
            .transform_point3(sole + Vec3::Y * up);
        assert!(close(fit.over_sole(p), up));
        assert!(close(fit.over_sole(p.with_x(-p.x)), up));
    }
    assert!(foot.size.y > 0.1 && foot.size.y < 0.2);
}
