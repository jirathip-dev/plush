use super::sample::BodyChannels;
use super::typing::{BONES, BodyType, CHANNELS, JOINTS, PALETTE};
use super::value::Value;
use crate::rig::PlushRigSkeleton;
use crate::types::PlushPalette;

pub(crate) const BONE_SLOTS: usize = 4;

const ROOT: &str = "root";

pub(crate) fn figure_names() -> Vec<(String, BodyType)> {
    let joints = JOINTS.iter().map(|n| ((*n).to_string(), BodyType::Vec3));
    let radii = (0..4).map(|i| (format!("tail{i}_r"), BodyType::Float));
    let colours = PALETTE.map(|key| (format!("palette.{key}"), BodyType::Vec3));
    [("p", BodyType::Vec3)]
        .iter()
        .chain(&CHANNELS)
        .map(|(n, t)| ((*n).to_string(), *t))
        .chain(joints)
        .chain(radii)
        .chain(colours)
        .collect()
}

pub(crate) fn prop_names() -> Vec<(String, BodyType)> {
    [("p", BodyType::Vec3), ("time_of_day", BodyType::Float)]
        .map(|(n, t)| (n.to_string(), t))
        .to_vec()
}

pub(crate) fn posed_bones() -> impl Iterator<Item = &'static str> {
    BONES.into_iter().filter(|b| *b != ROOT)
}

pub(crate) fn figure_values(
    sk: &PlushRigSkeleton,
    palette: &PlushPalette,
    channels: &BodyChannels,
) -> Vec<Value> {
    let float = |name: &str| Value::F(channels.floats.get(name).copied().unwrap_or(0.0));
    let mut out: Vec<Value> = CHANNELS
        .iter()
        .map(|(name, _)| match *name {
            "poke_at" => Value::V3(channels.poke_at),
            "look" => Value::V2(channels.look),
            other => float(other),
        })
        .collect();
    for sides in [sk.arm_root, sk.elbow(), sk.paw] {
        out.extend(sides.map(Value::V3));
    }
    out.extend(sk.tail.map(|t| Value::V3([t[0], t[1], t[2]])));
    out.extend(sk.tail.map(|t| Value::F(t[3])));
    out.extend(palette.named().map(|(_, colour)| Value::V3(colour)));
    for bone in posed_bones() {
        let frame = sk.frames(bone).first().copied().unwrap_or_default();
        let (rows, offset) = frame.inverse();
        out.extend(rows.map(Value::V3));
        out.push(Value::V3(offset));
    }
    out
}
