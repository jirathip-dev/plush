use crate::emit::{literal, print, rig_names, sided, wgsl_type};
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
        names: rig_names(),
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
    pub(crate) names: Vec<String>,
    pub(crate) head: &'static str,
    pub(crate) numbers: Vec<i32>,
}

impl Writer<'_> {
    fn prelude(&self, coarse: bool) -> (String, Vec<String>) {
        let mut names = self.names.clone();
        let mut out = String::from(self.head);
        for s in &self.body.spaces {
            let point = match bone(&s.bone) {
                Some(m) => format!("(rig.{m} * vec4<f32>(p, 1.0)).xyz"),
                None => "p".into(),
            };
            let scale = literal(&format!("{:?}", s.scale));
            writeln!(out, "    let s_{} = {point} / {scale};", s.name).ok();
            names.push(format!("s_{}", s.name));
        }
        for l in &self.body.lets {
            let value = print(&l.formula, &mut names, coarse);
            writeln!(out, "    let l_{} = {value};", l.name).ok();
            names.push(format!("l_{}", l.name));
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
        let (prelude, mut names) = self.prelude(coarse);
        let mut out = format!("\nfn {signature} -> PlushHit {{\n{prelude}");
        out.push_str("    var d = 1e9;\n    var part = -1;\n");
        for part in parts {
            let when = match &part.when {
                Some(w) => print(w, &mut names, coarse),
                None => "true".into(),
            };
            let number = self.numbers.get(part.material).copied().unwrap_or(-1);
            writeln!(
                out,
                "    if ({when}) {{\n        let dd = {};\n        if (dd < d) {{ d = dd; part = {number}; }}\n    }}",
                print(&part.d, &mut names, coarse),
            )
            .ok();
        }
        let fur = self
            .body
            .lets
            .iter()
            .any(|l| l.name == "fur_k" && l.formula.ty == BodyType::Float);
        let fur = if fur { "l_fur_k" } else { "1.0" };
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
            names.push(field.to_string());
        }
        for (paint, number) in self.body.paints.iter().zip(&self.numbers) {
            if *number < 0 {
                continue;
            }
            let mut local = names.clone();
            writeln!(out, "    if (part == {number}) {{").ok();
            for l in &paint.lets {
                writeln!(
                    out,
                    "        let q_{} = {};",
                    l.name,
                    print(&l.formula, &mut local, false)
                )
                .ok();
                local.push(format!("q_{}", l.name));
            }
            for rule in std::iter::once(&paint.base).chain(&paint.rules) {
                out.push_str(&apply(rule, &mut local));
            }
            out.push_str("    }\n");
        }
        out.push_str("    return PlushSurface(alb, spec, gloss, wrap, sheen, emit);\n}\n");
        out
    }
}

fn bone(name: &str) -> Option<String> {
    match name.split_once('.') {
        Some((field, side)) => Some(sided(field, side)),
        None if name == "root" => None,
        None => Some(name.to_string()),
    }
}

fn apply(rule: &ResolvedRule, names: &mut Vec<String>) -> String {
    let mut sets = String::new();
    for (field, formula) in &rule.sets {
        let value = print(formula, names, false);
        let field = names.get(*field).map_or("", String::as_str);
        write!(sets, " {field} = {value};").ok();
    }
    match &rule.when {
        Some(w) => format!("        if ({}) {{{sets} }}\n", print(w, names, false)),
        None => format!("        {}\n", sets.trim_start()),
    }
}
