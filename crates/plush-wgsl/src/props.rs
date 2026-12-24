use crate::rig::affine;
use crate::shader::{Shader, Writer, part_number};
use plushspec::body::resolve::ResolvedPart;
use plushspec::body::typing::PROP_NAMES;
use plushspec::rig::ry;
use plushspec::{Frame, Prop, SceneSpec};
use std::fmt::{self, Write};

/// The length of one `PlushPlaced`: a matrix and two `vec4`s.
pub const PLACED_BYTES: usize = 96;

const SKY: &str = "sky";
const PLACED: &str = "
fn plush_placed_edge(at: vec3<f32>, placed: PlushPlaced) -> f32 {
    if (placed.bound.w < 0.0) {
        return -1.0;
    }
    return length(at - placed.bound.xyz) - placed.bound.w;
}

fn plush_placed_point(at: vec3<f32>, placed: PlushPlaced) -> vec3<f32> {
    return (placed.to_prop * vec4<f32>(at, 1.0)).xyz;
}

fn plush_props_nearer(best: PlushHit, hit: PlushHit, first: i32) -> PlushHit {
    if (hit.distance >= best.distance) {
        return best;
    }
    return PlushHit(hit.distance, select(hit.part, hit.part + first, hit.part >= 0), hit.fur);
}
";

/// A scene places a prop by an id the caller did not hand over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropMissing {
    pub id: String,
}

impl fmt::Display for PropMissing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the scene places prop `{}`, which was not given",
            self.id
        )
    }
}

impl std::error::Error for PropMissing {}

struct Placed<'a> {
    prop: &'a Prop,
    kind: usize,
    first: i32,
}

fn placed<'a>(scene: &SceneSpec, props: &[&'a Prop]) -> Result<Vec<Placed<'a>>, PropMissing> {
    let mut kinds: Vec<&str> = Vec::new();
    let mut first = 0;
    scene
        .props
        .iter()
        .map(|at| {
            let prop = props
                .iter()
                .copied()
                .find(|p| p.id() == at.prop)
                .ok_or_else(|| PropMissing {
                    id: at.prop.clone(),
                })?;
            let kind = kinds
                .iter()
                .position(|k| *k == prop.id())
                .unwrap_or_else(|| {
                    kinds.push(prop.id());
                    kinds.len() - 1
                });
            let here = Placed { prop, kind, first };
            first += part_number(painted(prop).count());
            Ok(here)
        })
        .collect()
}

fn painted(prop: &Prop) -> impl Iterator<Item = &String> {
    prop.materials().iter().filter(|m| *m != SKY)
}

fn numbers(prop: &Prop) -> Vec<i32> {
    let mut next = 0;
    prop.materials()
        .iter()
        .map(|m| {
            if m == SKY {
                -2
            } else {
                next += 1;
                next - 1
            }
        })
        .collect()
}

/// The props a scene places, as WGSL joined after `shader`'s text, and the materials its part numbers name.
pub fn props_shader(scene: &SceneSpec, props: &[&Prop]) -> Result<Shader, PropMissing> {
    let placed = placed(scene, props)?;
    let mut wgsl = format!(
        "
struct PlushPlaced {{ to_prop: mat4x4<f32>, bound: vec4<f32>, knobs: vec4<f32> }}
struct PlushProps {{ placed: array<PlushPlaced, {}> }}
const PLUSH_PART_SKY: i32 = -2;
{PLACED}",
        placed.len().max(1)
    );
    let mut written = Vec::new();
    for here in &placed {
        if written.contains(&here.kind) {
            continue;
        }
        written.push(here.kind);
        let writer = Writer {
            body: here.prop.body(),
            names: PROP_NAMES.map(|(name, _)| name.to_string()).into(),
            head: "",
            numbers: numbers(here.prop),
        };
        let parts: Vec<&ResolvedPart> = here.prop.body().parts.iter().collect();
        let k = here.kind;
        let signature = format!("plush_prop_{k}(p: vec3<f32>, time_of_day: f32)");
        wgsl.push_str(&writer.distance(&signature, &parts, false, "d"));
        let signature =
            format!("plush_prop_{k}_surface(p: vec3<f32>, part: i32, time_of_day: f32)");
        wgsl.push_str(&writer.surface(&signature));
    }
    wgsl.push_str(&nearest(&placed));
    wgsl.push_str(&surface(&placed));
    let materials = placed
        .iter()
        .flat_map(|here| painted(here.prop).cloned())
        .collect();
    Ok(Shader { wgsl, materials })
}

fn nearest(placed: &[Placed]) -> String {
    let mut wgsl =
        String::from("\nfn plush_props_distance(at: vec3<f32>, props: PlushProps) -> PlushHit {\n");
    wgsl.push_str("    var best = PlushHit(1e9, -1, 0.0);\n");
    for (i, here) in placed.iter().enumerate() {
        let (k, first) = (here.kind, here.first);
        writeln!(
            wgsl,
            "    let placed_{i} = props.placed[{i}];
    let edge_{i} = plush_placed_edge(at, placed_{i});
    if (edge_{i} > 0.02) {{
        best = plush_props_nearer(best, PlushHit(edge_{i}, -1, 0.0), 0);
    }} else {{
        let hit_{i} = plush_prop_{k}(plush_placed_point(at, placed_{i}), placed_{i}.knobs.x);
        let scaled_{i} = PlushHit(hit_{i}.distance * placed_{i}.knobs.y, hit_{i}.part, hit_{i}.fur);
        best = plush_props_nearer(best, scaled_{i}, {first});
    }}"
        )
        .ok();
    }
    wgsl.push_str("    return best;\n}\n");
    wgsl
}

fn surface(placed: &[Placed]) -> String {
    let mut wgsl = String::from(
        "\nfn plush_props_surface(at: vec3<f32>, part: i32, props: PlushProps) -> PlushSurface {\n",
    );
    for (i, here) in placed.iter().enumerate() {
        let (k, first) = (here.kind, here.first);
        let end = first + part_number(painted(here.prop).count());
        writeln!(
            wgsl,
            "    if (part >= {first} && part < {end}) {{
        let placed = props.placed[{i}];
        return plush_prop_{k}_surface(plush_placed_point(at, placed), part - {first}, placed.knobs.x);
    }}"
        )
        .ok();
    }
    wgsl.push_str(
        "    return PlushSurface(vec3<f32>(0.5), 0.0, 8.0, 0.0, 0.0, vec3<f32>(0.0));\n}\n",
    );
    wgsl
}

/// The bytes of `PlushProps` for a scene's placements at a time of day (0 day, 1 dusk, 2 night).
pub fn placed_bytes(
    scene: &SceneSpec,
    props: &[&Prop],
    time_of_day: f32,
) -> Result<Vec<u8>, PropMissing> {
    let placed = placed(scene, props)?;
    let mut out = vec![0_u8; placed.len().max(1) * PLACED_BYTES];
    for ((at, here), bytes) in scene
        .props
        .iter()
        .zip(&placed)
        .zip(out.chunks_exact_mut(PLACED_BYTES))
    {
        let frame = Frame {
            rotation: ry(at.yaw),
            origin: at.at,
            s: at.scale,
        };
        let mut floats = affine(|p| frame.local(p));
        floats.extend(bound(here.prop, &frame));
        floats.extend([time_of_day, at.scale, f32::from(u8::from(at.shadowed)), 0.0]);
        for (b, f) in bytes.chunks_exact_mut(4).zip(floats) {
            b.copy_from_slice(&f.to_le_bytes());
        }
    }
    Ok(out)
}

fn bound(prop: &Prop, frame: &Frame) -> [f32; 4] {
    let Some([low, high]) = prop.bounds() else {
        return [0.0, 0.0, 0.0, -1.0];
    };
    let mid = [
        f32::midpoint(low[0], high[0]),
        f32::midpoint(low[1], high[1]),
        f32::midpoint(low[2], high[2]),
    ];
    let half: f32 = mid
        .iter()
        .zip(high)
        .map(|(m, h)| (h - m) * (h - m))
        .sum::<f32>()
        .sqrt();
    let [x, y, z] = frame.apply(mid);
    [x, y, z, half * frame.s]
}
