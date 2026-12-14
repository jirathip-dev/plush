use crate::emit::{Names, literal, wgsl_type};
use plushspec::Plush;
use plushspec::body::resolve::{ResolvedBody, ResolvedPart, ResolvedRule, SURFACE_FIELDS};
use plushspec::body::typing::BodyType;
use std::fmt::Write;

const HELPERS: &str = include_str!("helpers.wgsl");
const HITS: &str = "struct PlushHit { distance: f32, part: i32, fur: f32 }
struct PlushSurface { alb: vec3<f32>, spec: f32, gloss: f32, wrap: f32, sheen: f32, emit: vec3<f32> }
";
const FIGURE: &str = "    let p = (rig.to_figure * vec4<f32>(at, 1.0)).xyz;\n";

/// A plush's WGSL and the materials its part numbers name, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shader {
    pub wgsl: String,
    pub materials: Vec<String>,
}

/// The helpers, the rig, the part constants and the four functions of `plush`'s body.
#[must_use]
pub fn shader(plush: &Plush) -> Shader {
    let body = plush.body();
    let mut wgsl = format!("{HELPERS}\n{HITS}\n");
    for (i, material) in body.materials.iter().enumerate() {
        let name: String = material
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_uppercase()
                } else {
                    '_'
                }
            })
            .collect();
        writeln!(wgsl, "const PLUSH_PART_{name}: i32 = {i};").ok();
    }
    let writer = Writer {
        body,
        names: Names::rig(),
        head: FIGURE,
        numbers: (0..body.materials.len()).map(part_number).collect(),
    };
    let all: Vec<&ResolvedPart> = body.parts.iter().collect();
    let skin: Vec<&ResolvedPart> = body.parts.iter().filter(|p| p.material == 0).collect();
    let rig = "(at: vec3<f32>, rig: PlushRig)";
    let scaled = "d * rig.scale.x";
    wgsl.push_str(&writer.distance(&format!("plush_distance{rig}"), &all, false, scaled));
    wgsl.push_str(&writer.distance(&format!("plush_coarse{rig}"), &all, true, scaled));
    wgsl.push_str(&writer.distance(&format!("plush_skin{rig}"), &skin, true, scaled));
    wgsl.push_str(&writer.surface("plush_surface(at: vec3<f32>, part: i32, rig: PlushRig)"));
    Shader {
        wgsl,
        materials: body.materials.clone(),
    }
}

pub(crate) fn part_number(index: usize) -> i32 {
    i32::try_from(index).unwrap_or(i32::MAX)
}

pub(crate) struct Writer<'a> {
    pub(crate) body: &'a ResolvedBody,
    pub(crate) names: Names,
    pub(crate) head: &'static str,
    pub(crate) numbers: Vec<i32>,
}

impl Writer<'_> {
    fn prelude(&self, coarse: bool) -> (String, Names) {
        let mut names = self.names.clone();
        names.coarse = coarse;
        let mut out = String::from(self.head);
        for s in &self.body.spaces {
            let point = match bone(&s.bone) {
                Some(m) => format!("(rig.{m} * vec4<f32>(p, 1.0)).xyz"),
                None => "p".into(),
            };
            let scale = literal(&format!("{:?}", s.scale));
            writeln!(out, "    let s_{} = {point} / {scale};", s.name).ok();
            names.bind(&s.name, format!("s_{}", s.name), BodyType::Vec3);
        }
        for l in &self.body.lets {
            writeln!(out, "    let l_{} = {};", l.name, names.expr(&l.expr)).ok();
            names.bind(&l.name, format!("l_{}", l.name), l.ty);
        }
        (out, names)
    }

    pub(crate) fn distance(
        &self,
        signature: &str,
        parts: &[&ResolvedPart],
        coarse: bool,
        scaled: &str,
    ) -> String {
        let (prelude, names) = self.prelude(coarse);
        let mut out = format!("\nfn {signature} -> PlushHit {{\n{prelude}");
        out.push_str("    var d = 1e9;\n    var part = -1;\n");
        for part in parts {
            let when = part.when.as_ref().map_or("true".into(), |w| names.expr(w));
            let number = self.numbers.get(part.material).copied().unwrap_or(-1);
            writeln!(
                out,
                "    if ({when}) {{\n        let dd = {};\n        if (dd < d) {{ d = dd; part = {number}; }}\n    }}",
                names.expr(&part.d),
            )
            .ok();
        }
        let fur = self
            .body
            .lets
            .iter()
            .any(|l| l.name == "fur_k" && l.ty == BodyType::Float);
        let fur = if fur {
            names.get("fur_k")
        } else {
            "1.0".into()
        };
        writeln!(out, "    return PlushHit({scaled}, part, {fur});\n}}").ok();
        out
    }

    pub(crate) fn surface(&self, signature: &str) -> String {
        let (prelude, mut names) = self.prelude(false);
        let mut out = format!("\nfn {signature} -> PlushSurface {{\n{prelude}");
        for (field, ty) in SURFACE_FIELDS {
            let start = match field {
                "alb" => "vec3<f32>(0.5)",
                "gloss" => "8.0",
                "emit" => "vec3<f32>(0.0)",
                _ => "0.0",
            };
            writeln!(out, "    var {field}: {} = {start};", wgsl_type(ty)).ok();
            names.bind(field, field.to_string(), ty);
        }
        for (paint, number) in self.body.paints.iter().zip(&self.numbers) {
            if *number < 0 {
                continue;
            }
            let mut local = names.clone();
            writeln!(out, "    if (part == {number}) {{").ok();
            for l in &paint.lets {
                writeln!(out, "        let q_{} = {};", l.name, local.expr(&l.expr)).ok();
                local.bind(&l.name, format!("q_{}", l.name), l.ty);
            }
            for rule in std::iter::once(&paint.base).chain(&paint.rules) {
                out.push_str(&apply(rule, &local));
            }
            out.push_str("    }\n");
        }
        out.push_str("    return PlushSurface(alb, spec, gloss, wrap, sheen, emit);\n}\n");
        out
    }
}

fn bone(name: &str) -> Option<String> {
    let sided = |field: &str, side: &str| format!("{field}[{}]", u8::from(side == "R"));
    match name.split_once('.') {
        Some((field, side)) => Some(sided(field, side)),
        None if name == "root" => None,
        None => Some(name.to_string()),
    }
}

fn apply(rule: &ResolvedRule, names: &Names) -> String {
    let mut sets = String::new();
    for (field, e) in &rule.sets {
        write!(sets, " {field} = {};", names.expr(e)).ok();
    }
    match &rule.when {
        Some(w) => format!("        if ({}) {{{sets} }}\n", names.expr(w)),
        None => format!("        {}\n", sets.trim_start()),
    }
}
