use plushspec::Expr;
use plushspec::body::typing::{
    BodyType, CHANNELS, JOINTS, PALETTE, base_env, function_result, infer, prop_env,
};
use std::collections::BTreeMap;

const LANES: [&str; 4] = ["x", "y", "z", "w"];
const NEEDS_ONE_TYPE: [&str; 5] = ["min", "max", "pow", "step", "mix"];
const HELPED: [&str; 9] = [
    "smin",
    "ellipsoid",
    "round_cone",
    "torus",
    "heart",
    "segment",
    "vnoise",
    "worley",
    "sherpa",
];

#[derive(Clone)]
pub(crate) struct Names {
    wgsl: BTreeMap<String, String>,
    types: BTreeMap<String, BodyType>,
    pub(crate) coarse: bool,
}

impl Names {
    pub(crate) fn rig() -> Self {
        let mut wgsl = BTreeMap::new();
        let floats = CHANNELS.iter().filter(|(_, t)| *t == BodyType::Float);
        for (i, (name, _)) in floats.enumerate() {
            let lane = LANES.get(i % 4).copied().unwrap_or("x");
            wgsl.insert(
                (*name).to_string(),
                format!("rig.channels[{}].{lane}", i / 4),
            );
        }
        wgsl.insert("poke_at".into(), "rig.poke_at.xyz".into());
        wgsl.insert("look".into(), "rig.look.xy".into());
        for joint in JOINTS {
            let (field, index) = joint
                .strip_suffix("_L")
                .map(|f| (f, 0))
                .or_else(|| joint.strip_suffix("_R").map(|f| (f, 1)))
                .unwrap_or((joint, 0));
            let point = match field.strip_prefix("tail") {
                Some(i) => format!("rig.tail[{i}]"),
                None => format!("rig.{field}[{index}]"),
            };
            wgsl.insert(joint.to_string(), format!("{point}.xyz"));
        }
        for i in 0..4 {
            wgsl.insert(format!("tail{i}_r"), format!("rig.tail[{i}].w"));
        }
        for (i, key) in PALETTE.iter().enumerate() {
            wgsl.insert(format!("palette.{key}"), format!("rig.palette[{i}].xyz"));
        }
        wgsl.insert("p".into(), "p".into());
        Self {
            wgsl,
            types: base_env(),
            coarse: false,
        }
    }

    pub(crate) fn prop() -> Self {
        let wgsl = ["p", "time_of_day"].map(|n| (n.to_string(), n.to_string()));
        Self {
            wgsl: wgsl.into_iter().collect(),
            types: prop_env(),
            coarse: false,
        }
    }

    pub(crate) fn bind(&mut self, name: &str, wgsl: String, ty: BodyType) {
        self.wgsl.insert(name.to_string(), wgsl);
        self.types.insert(name.to_string(), ty);
    }

    pub(crate) fn get(&self, name: &str) -> String {
        self.wgsl
            .get(name)
            .cloned()
            .unwrap_or_else(|| name.to_string())
    }

    fn ty(&self, e: &Expr) -> BodyType {
        infer(e, &self.types).unwrap_or(BodyType::Float)
    }

    pub(crate) fn expr(&self, e: &Expr) -> String {
        match e {
            Expr::Number(n) => literal(n),
            Expr::Name(n) => self.get(n),
            Expr::Swizzle(base, field) => format!("{}.{field}", self.expr(base)),
            Expr::Unary(op, a) => format!("({op}{})", self.expr(a)),
            Expr::Binary(op, a, b) => format!("({} {op} {})", self.expr(a), self.expr(b)),
            Expr::Ternary(c, a, b) => format!(
                "select({}, {}, {})",
                self.expr(b),
                self.expr(a),
                self.expr(c)
            ),
            Expr::Call(f, args) => self.call(f, args),
        }
    }

    fn call(&self, f: &str, args: &[Expr]) -> String {
        let types: Vec<BodyType> = args.iter().map(|a| self.ty(a)).collect();
        let out = function_result(f, &types).unwrap_or(BodyType::Float);
        let splat = |a: &Expr| match (self.ty(a), out) {
            (BodyType::Float, BodyType::Vec2 | BodyType::Vec3) => {
                format!("{}({})", wgsl_type(out), self.expr(a))
            }
            _ => self.expr(a),
        };
        let first = args.first().map(|a| self.expr(a)).unwrap_or_default();
        let joined = args
            .iter()
            .map(|a| self.expr(a))
            .collect::<Vec<_>>()
            .join(", ");
        let splatted = args.iter().map(splat).collect::<Vec<_>>().join(", ");
        let suffix = match out {
            BodyType::Vec2 => "2",
            BodyType::Vec3 => "3",
            BodyType::Float | BodyType::Bool => "",
        };
        match f {
            "vec2" | "vec3" => format!("{}({joined})", wgsl_type(out)),
            "lin" => format!("pow({first}, {}(2.2))", wgsl_type(out)),
            "normalize" if out == BodyType::Float => format!("({first} / abs({first}))"),
            "fract" => format!("plush_fract{suffix}({joined})"),
            "smoothstep" => format!("plush_smoothstep{suffix}({splatted})"),
            "clamp" => {
                let edges: Vec<String> = args.iter().map(splat).collect();
                match edges.as_slice() {
                    [x, lo, hi] => format!("min(max({x}, {lo}), {hi})"),
                    _ => format!("clamp({splatted})"),
                }
            }
            "sherpa" if self.coarse => "0.0".into(),
            "bead_eye" => format!(
                "plush_bead_eye({joined}, {}, {})",
                self.get("eye_kind"),
                self.get("blink")
            ),
            "eye_dir" => format!("plush_eye_dir({joined}, {})", self.get("look")),
            _ if HELPED.contains(&f) => format!("plush_{f}({joined})"),
            _ if NEEDS_ONE_TYPE.contains(&f) => format!("{f}({splatted})"),
            _ => format!("{f}({joined})"),
        }
    }
}

pub(crate) fn wgsl_type(t: BodyType) -> &'static str {
    match t {
        BodyType::Float => "f32",
        BodyType::Vec2 => "vec2<f32>",
        BodyType::Vec3 => "vec3<f32>",
        BodyType::Bool => "bool",
    }
}

pub(crate) fn literal(lexeme: &str) -> String {
    if lexeme.contains(['.', 'e', 'E']) {
        format!("{lexeme}f")
    } else {
        format!("{lexeme}.0f")
    }
}
