use loom_render::Vec2;

use super::*;

#[test]
fn a_sleeve_is_slim_on_a_thin_arm_down_to_a_half() {
    let slim = |round: f32| {
        let pattern = body(Build {
            arm: [0.44, round, round],
            ..Build::default()
        });
        let tape = Tape::new(&pattern, &field(&pattern));
        (tape.slim, tape.unit)
    };
    let (own, unit) = slim(0.07);
    assert!(close(own, 0.07 / (0.095 * unit)) && own < 0.95 && own > 0.55);
    assert!(close(slim(0.02).0, 0.5) && close(slim(0.3).0, 1.0));
}

#[test]
fn a_face_is_as_large_as_its_eyes_brows_and_mouth_need() {
    let skull = Vec3::new(0.82, 0.74, 0.74);
    let measured = |change: fn(&mut Pattern)| {
        let mut own = body(Build::default());
        let face = &mut own.face;
        (face.eye.at, face.eye.size) = (Vec2::new(0.25, 0.05), 0.1);
        if let Some(brow) = &mut face.brow {
            (brow.at.y, brow.arch, brow.thick) = (0.15, 0.03, 0.01);
        }
        if let Some(mouth) = &mut face.mouth {
            (mouth.at.y, mouth.open) = (-0.2, 0.1);
        }
        change(&mut own);
        let tape = Tape::new(&own, &field(&own));
        assert!(close(tape.brow, high(&tape, skull) + 0.012 * tape.unit));
        (tape.face, tape.eye)
    };
    let holds = |face: [f32; 3], low: f32, high: f32, side: f32| {
        let wanted = [
            f32::midpoint(low, high),
            side + 0.041,
            (high - low) * 0.5 + 0.0333,
        ];
        let pairs = face.into_iter().zip(wanted);
        assert!(
            pairs.clone().all(|(a, b)| close(a, b)),
            "{face:?} {wanted:?}"
        );
    };
    let (face, eye) = measured(|_| ());
    holds(face, -0.26, 0.19, 0.30);
    assert!(eye.distance(Vec3::new(0.25, 0.05, 0.05)) < 1e-6);
    let (face, _) = measured(|own| own.face.eye.at.x = 0.1);
    holds(face, -0.26, 0.19, 0.246);
    let (face, _) = measured(|own| own.face.eye.at.y = 0.3);
    holds(face, -0.26, 0.35, 0.30);
    let (face, _) = measured(|own| {
        own.face.brow = None;
        own.face.mouth = None;
    });
    holds(face, -0.222, 0.10, 0.30);
    let (face, eye) = measured(|own| {
        own.face.eye.backing = Some((own.stuff, 1.5));
        own.face.mouth = own.face.mouth.map(|mouth| crate::pattern::MouthMark {
            at: Vec2::ZERO,
            ..mouth
        });
    });
    holds(face, -0.222, 0.19, 0.325);
    assert!(close(eye.z, 0.075));
}

fn high(tape: &Tape, skull: Vec3) -> f32 {
    let [middle, _, half] = tape.face;
    middle + half - skull.y * 0.045
}
