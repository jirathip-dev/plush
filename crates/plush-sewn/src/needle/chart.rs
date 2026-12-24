use loom_render::{Vec2, Vec3};

use crate::count::float;
use crate::form::field::Field;
use crate::pattern::Bone;
use crate::stuff::{Fabric, TILE};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Chart {
    bone: Bone,
    from: Vec3,
    to: Vec3,
    round: f32,
}

pub(crate) const fn wound(fabric: Fabric) -> bool {
    fabric.weave().gauge.is_some()
}

const CHARTED: [Bone; 8] = [
    Bone::Hips,
    Bone::Head,
    Bone::Tail,
    Bone::Ear,
    Bone::Arm,
    Bone::Leg,
    Bone::Foot,
    Bone::Wing,
];

pub(crate) fn charts(field: &Field) -> Vec<Chart> {
    let own = |bone: Bone| {
        let frame = field.frame(bone);
        let at = frame.w_axis.truncate();
        let axis = match bone {
            Bone::Hips | Bone::Head => Vec3::Y,
            Bone::Foot => -frame.z_axis.truncate(),
            _ => frame.y_axis.truncate(),
        };
        let reach = |towards: Vec3| {
            let mut far = 0.0;
            for i in 1..60_usize {
                let on = float(i) * 0.02 * field.unit;
                let d = field.from(at + towards * on, |piece| piece.bone.whole() == bone);
                if d < 0.0 {
                    far = on;
                }
            }
            far
        };
        let (up, down) = (reach(axis), reach(-axis));
        let mid = at + axis * (up - down) * 0.5;
        let half = f32::midpoint(up, down);
        let aside = axis.any_orthonormal_vector();
        let girth = [aside, axis.cross(aside)].map(|to| {
            let inside = (0..40_usize).map(|i| float(i) * 0.02 * field.unit);
            let own =
                |far: &f32| field.from(mid + to * *far, |piece| piece.bone.whole() == bone) < 0.0;
            inside.take_while(own).last().unwrap_or(0.0)
        });
        let round = f32::midpoint(girth[0], girth[1]);
        let round = round.clamp(0.02 * field.unit, half.max(0.021 * field.unit));
        let core = axis * (half - round).max(0.0);
        Chart {
            bone,
            from: mid + core,
            to: mid - core,
            round,
        }
    };
    CHARTED.map(own).to_vec()
}

pub(crate) fn chart_of(charts: &[Chart], bone: Bone) -> usize {
    let found = charts.iter().position(|chart| chart.bone == bone.whole());
    found.unwrap_or(0)
}

impl Chart {
    pub(crate) fn uv(&self, fabric: Fabric, unit: f32, p: Vec3) -> (Vec2, f32) {
        let Some(gauge) = fabric.weave().gauge.map(|gauge| gauge * unit) else {
            return (Vec2::ZERO, 0.0);
        };
        let right = p.x >= 0.0 || !self.bone.paired();
        let own = if right { p } else { p.with_x(-p.x) };
        let axis = (self.from - self.to).normalize_or(Vec3::Y);
        let long = (self.from - self.to).length();
        let along = (own - self.to).dot(axis).clamp(0.0, long);
        let out = own - (self.to + axis * along);
        let level = if axis.z.abs() > 0.8 {
            Vec3::NEG_Y
        } else {
            Vec3::Z
        };
        let aside = axis.cross(level).normalize_or(Vec3::X);
        let ahead = aside.cross(axis);
        let turn = out.dot(aside).atan2(out.dot(ahead)) / std::f32::consts::TAU;
        let tilt = (out.dot(axis) / out.length().max(1e-6))
            .clamp(-1.0, 1.0)
            .asin();
        let tiles = float(TILE);
        let around = (self.round * std::f32::consts::TAU / (gauge * tiles))
            .round()
            .max(1.0);
        let rows = (along + self.round * tilt) / (gauge * 0.8 * tiles);
        let side = if right { 1.0 } else { -1.0 };
        (Vec2::new(turn * around * side, -rows), around)
    }
}
