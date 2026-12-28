use loom_render::{Mat4, Vec2, Vec3};

use crate::count::{float, mix, step};
use crate::face::lips::{Lips, lip_columns, parting};
use crate::face::mask::{Anchor, FACE, Mask, Part, ROWS, axes, mirrored_anchor, part};
use crate::form::joints::BODY;
use crate::pattern::EyeKind;
use plush_loom::{Face, Gaze};

const CLOSED: f32 = 22.0;
const MEETING: f32 = 0.2;
const SUNK: Vec3 = Vec3::new(0.85, 0.85, 0.5);
const STARE: f32 = 0.3;
const NEAREST: f32 = 0.25;
const KEEN: f32 = 1.6;
const UNDER_SMILE: f32 = 0.438;
const UNDER_FROWN: f32 = 0.58;
const APART: f32 = 0.75;

pub(super) fn about(at: Vec3, turn: Mat4) -> Mat4 {
    Mat4::from_translation(at) * turn * Mat4::from_translation(-at)
}

impl Mask {
    pub(crate) fn palette(&self, head: Mat4, face: &Face) -> [Mat4; FACE] {
        let mut joints = [head; FACE];
        let mut set = |which: Part, right: bool, own: Mat4| {
            if let Some(slot) = joints.get_mut(part(which, right) - BODY) {
                *slot = head * own;
            }
        };
        for right in [false, true] {
            self.pose_eye(head, face, right, &mut set);
            self.pose_brow(face, right, &mut set);
        }
        if let Some(lips) = &self.lips {
            let opens = self.marks.mouth.is_some_and(|mouth| mouth.open > 0.0);
            let open = if opens { face.open } else { 0.0 };
            pose_lips(lips, &Face { open, ..*face }, &mut set);
        }
        joints
    }

    fn pose_eye(
        &self,
        head: Mat4,
        face: &Face,
        right: bool,
        set: &mut impl FnMut(Part, bool, Mat4),
    ) {
        let eye = mirrored_anchor(self.eye, right);
        let (wide, squint) = (face.wide.of(right), face.squint.of(right));
        let upper = (1.0 + wide.min(0.0)).min((1.0 - squint).max(0.94));
        let blink = face.blink.of(right);
        let open = upper * (1.0 - blink);
        let shut = 1.0 - (open / MEETING).min(1.0);
        let risen = shut.max(blink * blink);
        let low = (1.0 - 0.85 * squint).min(mix(0.88, 1.0, open)) * (1.0 - risen);
        let grown = 1.0 + STARE * wide.max(0.0);
        let swell = about(eye.at, Mat4::from_scale(Vec3::splat(grown)));
        let aim = aimed(&face.gaze, head, eye.at, NEAREST * self.unit);
        let slid = Mat4::from_translation(self.slide(aim, right));
        let sunk = Mat4::from_scale(Vec3::ONE.lerp(SUNK, shut));
        let behind = match self.marks.eye.kind {
            EyeKind::Painted => swell * self.on_ball(eye, sunk),
            _ => swell,
        };
        set(Part::Behind, right, behind);
        let rolled = self.on_ball(eye, sunk * self.roll(aim * (1.0 - shut)));
        set(Part::Eye, right, slid * swell * rolled);
        let over = self.lid(eye, mix(CLOSED, -88.0, open), open, grown);
        set(Part::Upper, right, slid * over);
        let under = self.lid(eye, mix(CLOSED, 88.0, low), low, grown);
        set(Part::Lower, right, slid * under);
    }

    fn slide(&self, aim: Vec2, right: bool) -> Vec3 {
        let side = if right { 1.0 } else { -1.0 };
        let [out, inward, up, down] = self.glide;
        let across = if aim.x * side > 0.0 { out } else { inward };
        let along = if aim.y > 0.0 { up } else { down };
        let moved = across * aim.x.abs() + along * aim.y.abs();
        moved.with_x(side * moved.x)
    }

    fn roll(&self, aim: Vec2) -> Mat4 {
        let most = match self.marks.eye.kind {
            EyeKind::Bead => 0.70,
            EyeKind::Button => 0.20,
            EyeKind::Painted => 0.42,
        };
        Mat4::from_rotation_y(aim.x * most) * Mat4::from_rotation_x(-aim.y * most)
    }

    fn on_ball(&self, eye: Anchor, turn: Mat4) -> Mat4 {
        let [aside, up, out] = axes(eye);
        let frame = Mat4::from_cols(
            aside.extend(0.0),
            up.extend(0.0),
            out.extend(0.0),
            eye.at.extend(1.0),
        );
        let deep = Mat4::from_scale(Vec3::new(1.0, 1.0, self.depth()));
        frame * deep * turn * deep.inverse() * frame.inverse()
    }

    fn lid(&self, eye: Anchor, degrees: f32, open: f32, grown: f32) -> Mat4 {
        let shrink = grown * mix(1.0, 0.78, step(0.86, 1.0, open));
        let turn =
            Mat4::from_rotation_x(degrees.to_radians()) * Mat4::from_scale(Vec3::splat(shrink));
        self.on_ball(eye, turn)
    }
}

fn pose_lips(lips: &Lips, face: &Face, set: &mut impl FnMut(Part, bool, Mat4)) {
    for right in [false, true] {
        let pull = lips.corner(face.smile.of(right), right);
        set(Part::Corner, right, Mat4::from_translation(pull));
    }
    for (column, u) in lip_columns().enumerate() {
        let smile = face.smile.of(u > 0.0);
        let along = follows(u, smile);
        let whole = lips.corner(smile, u > 0.0) * along;
        let set_face = lips.corner(smile.clamp(-0.5, 0.5), u > 0.0) * along;
        for row in 1..=ROWS {
            let far = face.open * float(row) / float(ROWS) * parting(u);
            let drop = lips.drop(column, far);
            let pull = drop + whole - set_face * parted(face.open, drop, set_face);
            set(Part::Lip(column, row), false, Mat4::from_translation(pull));
        }
    }
}

fn follows(u: f32, smile: f32) -> f32 {
    match (u.abs() > 0.6, smile > 0.0) {
        (true, true) => UNDER_SMILE,
        (true, false) => UNDER_FROWN,
        (false, true) => 0.0,
        (false, false) => u.abs().powi(3),
    }
}

fn parted(open: f32, drop: Vec3, set_face: Vec3) -> f32 {
    let parted = step(0.0, 0.3, open);
    if set_face.y < 0.0 {
        parted.min(APART * drop.y / set_face.y).max(0.0)
    } else {
        parted
    }
}

fn aimed(gaze: &Gaze, head: Mat4, eye: Vec3, nearest: f32) -> Vec2 {
    if gaze.pull <= 0.0 || !gaze.at.is_finite() {
        return Vec2::ZERO;
    }
    let to = head.inverse().transform_point3(gaze.at) - eye;
    let far = to.abs().max_element().max(nearest);
    let (to, soft) = (to / far, nearest / far);
    let way = to.truncate() / (to.length_squared() + soft * soft).sqrt();
    let way = way * KEEN;
    let way = way / (1.0 + way.length_squared()).sqrt();
    if way.is_finite() {
        way * gaze.pull
    } else {
        Vec2::ZERO
    }
}
