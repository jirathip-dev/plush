use naga::valid::{Capabilities, ValidationFlags, Validator};
use naga::{Module, TypeInner};
use plush_wgsl::{RIG_BYTES, rig_bytes, shader};
use plushspec::body::typing::{BodyType, CHANNELS};
use plushspec::rig::ry;
use plushspec::{BodyChannels, Frame, Placement, Plush, PlushRigPose, PlushRigSkeleton};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[path = "wgsl/body.rs"]
mod body;
#[path = "wgsl/props.rs"]
mod props;

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn fixture(name: &str) -> Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/fixtures");
    Ok(fs::read_to_string(root.join(name))?)
}

fn validated(text: &str) -> Result<Module> {
    let module = naga::front::wgsl::parse_str(text).map_err(|e| e.emit_to_string(text))?;
    Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|e| e.emit_to_string(text))?;
    Ok(module)
}

fn close(got: &[f32], want: &[f32], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g - w).abs() <= 1e-5 * w.abs().max(1.0),
            "{what}: {got:?} != {want:?}"
        );
    }
}

fn transformed(m: &[f32], p: [f32; 3]) -> Vec<f32> {
    (0..3)
        .map(|row| {
            let column = |c: usize| m.get(c * 4 + row).copied().unwrap_or(f32::NAN);
            column(0) * p[0] + column(1) * p[1] + column(2) * p[2] + column(3)
        })
        .collect()
}

struct Scene {
    plush: Plush,
    skeleton: PlushRigSkeleton,
    channels: BodyChannels,
    place: Placement,
}

fn scene() -> Result<Scene> {
    let plush = Plush::read(&fixture("neutral-plush.plush.json")?)?;
    let skeleton = plush.skeleton(&PlushRigPose::default(), [0.3, -0.1]);
    let mut channels = BodyChannels::default();
    for (n, (name, _)) in (1_u16..).zip(CHANNELS) {
        channels.floats.insert(name.to_string(), f32::from(n) * 0.1);
    }
    channels.poke_at = [0.1, 0.5, 0.3];
    channels.look = [0.2, -0.4];
    let world = Frame {
        rotation: ry(0.7),
        origin: [0.4, 0.1, -0.3],
        s: 1.3,
    };
    let place = Placement { world, squash: 0.1 };
    Ok(Scene {
        plush,
        skeleton,
        channels,
        place,
    })
}

#[test]
fn rig_bytes_fill_each_member_where_naga_lays_out_plush_rig() -> Result {
    let s = scene()?;
    let module = validated(&shader(&s.plush).wgsl)?;
    let rig = module
        .types
        .iter()
        .find(|(_, t)| t.name.as_deref() == Some("PlushRig"));
    let Some((_, ty)) = rig else {
        return Err("no PlushRig".into());
    };
    let TypeInner::Struct { members, span } = &ty.inner else {
        return Err("PlushRig is not a struct".into());
    };
    assert_eq!(usize::try_from(*span)?, RIG_BYTES);
    let bytes = rig_bytes(&s.plush, &s.skeleton, &s.channels, &s.place);
    let floats: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|b| b.try_into().map(f32::from_le_bytes))
        .collect::<std::result::Result<_, _>>()?;
    let mut covered = 0;
    for member in members {
        let name = member.name.as_deref().ok_or("unnamed member")?;
        let at = usize::try_from(member.offset)? / 4;
        let want = expected(&s, name)?;
        let got = floats.get(at..at + want.len()).ok_or(name)?;
        check(&s, name, got, &want);
        covered += want.len();
    }
    assert_eq!(covered * 4, RIG_BYTES);
    Ok(())
}

fn expected(s: &Scene, name: &str) -> Result<Vec<f32>> {
    let sk = &s.skeleton;
    let points = |v: &[[f32; 3]]| v.iter().flat_map(|p| [p[0], p[1], p[2], 0.0]).collect();
    Ok(match name {
        "to_figure" | "hips" | "head" => vec![0.0; 16],
        "leg" | "shin" | "shoe" => vec![0.0; 32],
        "arm_root" => points(&sk.arm_root),
        "elbow" => points(&sk.elbow()),
        "paw" => points(&sk.paw),
        "tail" => sk.tail.iter().flatten().copied().collect(),
        "palette" => {
            let named = s.plush.spec().palette.named();
            points(&named.map(|(_, c)| c))
        }
        "channels" => CHANNELS
            .iter()
            .filter(|(_, t)| *t == BodyType::Float)
            .map(|(n, _)| s.channels.floats.get(*n).copied().unwrap_or(f32::NAN))
            .collect(),
        "poke_at" => points(&[s.channels.poke_at]),
        "look" => vec![s.channels.look[0], s.channels.look[1], 0.0, 0.0],
        "bound" | "scale" => vec![0.0; 4],
        other => return Err(format!("PlushRig member `{other}` has no check").into()),
    })
}

fn check(s: &Scene, name: &str, got: &[f32], want: &[f32]) {
    let sk = &s.skeleton;
    let probe = [0.3, 0.7, -0.2];
    let (world, q) = (s.place.world, s.place.squash);
    let frames: &[Frame] = match name {
        "hips" => &[sk.hips],
        "head" => &[sk.head],
        "leg" => &sk.leg,
        "shin" => &sk.shin,
        "shoe" => &sk.shoe,
        _ => &[],
    };
    match name {
        "to_figure" => {
            let local = world.local(probe);
            let squashed = [
                local[0] / (1.0 + q / 2.0),
                local[1] / (1.0 - q),
                local[2] / (1.0 + q / 2.0),
            ];
            close(&transformed(got, probe), &squashed, name);
        }
        "bound" => {
            let mut inside = sk.points();
            inside.extend_from_slice(&s.plush.body().bound);
            for p in inside {
                let stretched = [
                    p[0] * (1.0 + q / 2.0),
                    p[1] * (1.0 - q),
                    p[2] * (1.0 + q / 2.0),
                ];
                let w = world.apply(stretched);
                let d: f32 = w.iter().zip(got).map(|(a, b)| (a - b) * (a - b)).sum();
                assert!(
                    d.sqrt() <= got.get(3).copied().unwrap_or(0.0),
                    "{p:?} outside the bound"
                );
            }
        }
        "scale" => close(got, &[world.s * (1.0 - q), 0.0, 0.0, 0.0], name),
        _ if !frames.is_empty() => {
            for (frame, m) in frames.iter().zip(got.chunks_exact(16)) {
                close(&transformed(m, probe), &frame.local(probe), name);
            }
        }
        _ => close(got, want, name),
    }
}

#[test]
fn fleece_composes_with_body_and_fragment_derivatives() -> Result {
    let mut source = shader(&scene()?.plush).wgsl;
    source.push_str(plush_wgsl::FLEECE_WGSL);
    source.push_str(
        r"
@fragment fn coat(@location(0) rest: vec3<f32>) -> @location(0) vec4<f32> {
    let cell = rest * 36.0;
    let t = 0.35;
    let offset = plush_pile_offset(t, 1.0, 0.025);
    let footprint = length(fwidth(cell));
    let tint = plush_fabric_tint(cell, footprint, 1.0);
    let fold = plush_fold(rest, 0.1, 0.6, 0.025, 0.055);
    let delta = plush_face_offset(rest, vec3<f32>(0.2), vec3<f32>(0.12), rest, vec4<f32>(0.5));
    return plush_fleece(cell, footprint, t, 1.0, 10u, 3.0, (fold + delta + vec3<f32>(offset)) * tint);
}",
    );
    validated(&source)?;
    Ok(())
}

#[test]
fn drawable_budget_preserves_orientation_and_skips_hidden_views() {
    use plush_wgsl::drawable_size;
    assert_eq!(drawable_size([1206, 2622], 2400), Some([1104, 2400]));
    assert_eq!(drawable_size([2622, 1206], 2400), Some([2400, 1104]));
    assert_eq!(drawable_size([30, 40], 2400), Some([30, 40]));
    assert_eq!(drawable_size([0, 40], 2400), None);
    assert_eq!(drawable_size([40, 0], 2400), None);
    assert_eq!(drawable_size([40, 30], 0), None);
    assert_eq!(drawable_size([1, u32::MAX], 1), Some([1, 1]));
    assert_eq!(drawable_size([u32::MAX; 2], u32::MAX), Some([u32::MAX; 2]));
}
