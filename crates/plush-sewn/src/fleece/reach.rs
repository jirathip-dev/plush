use std::f32::consts::PI;

use loom_render::{Coat, Vec2};

const WOOL: f32 = 0.8;
const LYING: f32 = 0.2;
const ARCH: f32 = 0.55;
const BOW: f32 = 0.65;
const SUNK: f32 = 0.08;
const LOOSE: f32 = 0.17;

pub(super) fn reach(coat: &Coat) -> f32 {
    let rise = 1.0 + (LYING - 1.0) * coat.lean.clamp(0.0, 1.0);
    let run = (1.0 - rise * rise).max(0.0).sqrt();
    if coat.wool > 0.0 {
        let coil = (LOOSE * coat.wool / coat.length.max(f32::MIN_POSITIVE)).min(1.0);
        return (Vec2::new(rise * 0.8, run * 0.6).length() + coil).max(WOOL);
    }
    let curl = coat.curl.clamp(0.0, 1.0);
    let far = (0..=32_u8).map(|step| {
        let t = f32::from(step) / 32.0;
        let arch = Vec2::from_angle(PI * t).y * curl;
        let up = rise * t + arch * ARCH - SUNK * (1.0 - t);
        up.hypot(run * t).hypot(arch * BOW)
    });
    far.fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coat([curl, lean, wool]: [f32; 3]) -> Coat {
        Coat {
            length: 1.0,
            curl,
            lean,
            wool,
            ..Coat::default()
        }
    }

    #[test]
    fn fur_gets_as_far_as_loom_draws_it() {
        let told = [
            ([0.0, 0.0, 0.0], 1.0),
            ([0.0, 1.0, 0.0], 1.0),
            ([1.0, 0.0, 0.0], 1.255_998),
            ([0.85, 0.55, 0.0], 1.048_341),
            ([1.0, 1.0, 0.0], 1.049_451),
        ];
        for (shape, far) in told {
            let own = reach(&coat(shape));
            assert!((own - far).abs() < 2e-3, "{shape:?}: {own}, not {far}");
        }
    }

    #[test]
    fn wool_gets_no_farther_than_it_is_held_to() {
        let told = [
            ([0.92, 0.51, 0.313_333], 0.686_391),
            ([0.68, 0.75, 0.4], 0.647_608),
            ([1.0, 0.0, 1.0], 0.817_863),
            ([0.5, 0.3, 4.0], 1.057_582),
            ([0.5, 1.0, 8.0], 1.203_987),
        ];
        for (shape, far) in told {
            let own = reach(&coat(shape));
            assert!(own >= far && own < far + 0.5, "{shape:?}: {own} for {far}");
        }
    }
}
