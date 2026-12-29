use loom_render::Vec3;

use super::cut::{Garment, Past};
use crate::count::{mix, step};
use crate::form::field::joined;
use crate::form::solid::ellipsoid;
use crate::form::tape::Fit;
use crate::pattern::{Bone, Form};

pub(super) const BELT: f32 = 0.044;
const SOFT: f32 = 0.05;

pub(super) fn belt(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    Past::open((p.y - fit.tape.waist).abs() - BELT * fit.tape.unit)
}

pub(super) fn boots(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let tape = fit.tape;
    let top = mix(tape.ankle, tape.hip, own.length).max(tape.ankle + 0.03 * tape.unit);
    Past::open(p.y - top)
}

pub(super) fn breastplate(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    let unit = fit.tape.unit;
    let arms = 0.052 * unit - fit.away(p, &[Bone::Arm, Bone::Fore]);
    let low = fit.tape.waist + 0.015 * unit - p.y;
    Past::open(fit.neck(p, 0.055).max(arms).max(low))
}

pub(super) fn cape(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    let reach = fit.off_head(p) - 0.115 * fit.tape.unit;
    Past::open(fit.neck(p, 0.035).max(reach))
}

pub(super) fn coat(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let tape = fit.tape;
    let gap = 0.05 * tape.unit + 0.10 * (p.y - tape.waist).max(0.0);
    let ahead = p.z - fit.field.frame(Bone::Hips).w_axis.z;
    let shirt = sleeved(fit, own, p, 0.045);
    Past {
        open: shirt.open.max((gap - p.x).min(ahead)),
        ..shirt
    }
}

pub(super) fn gloves(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    Past::open((1.0 - own.length) * fit.tape.reach - fit.along_arm(p))
}

pub(super) fn helm(fit: &Fit, _: &Garment, p: Vec3) -> Past {
    let (tape, skull) = (fit.tape, fit.tape.shape.head.skull);
    let q = tape.head.transform_point3(p);
    let ahead = step(-0.02, 0.20, q.z / skull.z);
    let line = mix(-0.14 * skull.y, tape.brow, ahead);
    Past::open((line - q.y).max(fit.ears(p, 0.020)))
}

pub(super) fn point(fit: &Fit, p: Vec3, d: f32) -> f32 {
    let skull = fit.tape.shape.head.skull;
    let q = fit.tape.head.transform_point3(p);
    let tip = Form::Bar {
        to: skull * Vec3::new(0.0, 0.05, -0.36),
        from: skull.x * 0.24,
        end: skull.x * 0.055,
    };
    let from = skull * Vec3::new(0.0, 0.22, -0.26);
    joined(d, tip.distance(q - from), 0.10 * fit.tape.unit)
}

pub(super) fn hood(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let unit = fit.tape.unit;
    let q = fit.tape.head.transform_point3(p);
    let [middle, wide, high] = fit.tape.face;
    let off = ellipsoid(
        Vec3::new(q.x, q.y - middle, 0.0),
        Vec3::new(wide, high, 1.0),
    );
    let skull = fit.tape.shape.head.skull;
    let back = 0.08 * skull.z;
    let crown = (q.y - 0.19 * skull.y).max(back);
    let face = joined(-off, q.z - crown, SOFT * unit);
    let eye = fit.tape.eye;
    let round = eye.z * 1.22 + 0.010 * unit - (q.x - eye.x).hypot(q.y - eye.y);
    let eyes = joined(round, q.z - back, SOFT * unit);
    let face = -joined(-face, -eyes, SOFT * unit);
    let mantle = fit.off_head(p) - (0.08 + 0.14 * own.length) * unit;
    Past::open(face.max(mantle.min(-q.y)).max(fit.ears(p, 0.014)))
}

pub(super) fn crease(fit: &Fit, p: Vec3) -> bool {
    let body = fit.away(p, &[Bone::Hips, Bone::Arm]);
    fit.off_head(p).max(body) < 0.10 * fit.tape.unit
}

pub(super) fn trousers(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    let tape = fit.tape;
    let end = mix(tape.hip, tape.ankle, own.length) + 0.02 * tape.unit;
    Past {
        open: end - p.y,
        join: p.y - tape.waist - 0.05 * tape.unit,
    }
}

pub(super) fn shirt(fit: &Fit, own: &Garment, p: Vec3) -> Past {
    sleeved(fit, own, p, 0.030)
}

fn sleeved(fit: &Fit, own: &Garment, p: Vec3, neck: f32) -> Past {
    let (tape, arm) = (fit.tape, fit.armward(p));
    let cuff = fit.along_arm(p) - own.sleeve * tape.reach - 0.01 * tape.unit;
    Past {
        open: fit.neck(p, neck).max(cuff.min(arm)),
        join: (tape.waist - 0.02 * tape.unit - p.y).min(-arm),
    }
}
