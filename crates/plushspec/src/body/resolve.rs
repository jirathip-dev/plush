use super::BodyError;
use super::expr::Expr;
use super::inputs::{figure_names, prop_names};
use super::ir::{Formula, Scope};
use super::lower::lower;
use super::model::{PlushBody, PlushLet, PlushPaint, PlushSpace};
use super::program::Program;
use super::typing::{BONES, BodyType};
use std::collections::BTreeMap;

/// The surface fields a paint rule may set, in their fixed order.
pub const SURFACE_FIELDS: [(&str, BodyType); 6] = [
    ("alb", BodyType::Vec3),
    ("spec", BodyType::Float),
    ("gloss", BodyType::Float),
    ("wrap", BodyType::Float),
    ("sheen", BodyType::Float),
    ("emit", BodyType::Vec3),
];

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedLet {
    pub name: String,
    pub formula: Formula,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSpace {
    pub name: String,
    pub bone: String,
    pub scale: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPart {
    pub material: usize,
    pub d: Formula,
    pub when: Option<Formula>,
}

/// One paint rule; each set names the register of its surface field.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedRule {
    pub when: Option<Formula>,
    pub sets: Vec<(usize, Formula)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPaint {
    pub base: ResolvedRule,
    pub lets: Vec<ResolvedLet>,
    pub rules: Vec<ResolvedRule>,
}

/// A body compiled over registers: its host's names, spaces, lets, then a paint's `SURFACE_FIELDS` and lets; a copy with changed formulas samples as before.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedBody {
    pub spaces: Vec<ResolvedSpace>,
    pub lets: Vec<ResolvedLet>,
    pub parts: Vec<ResolvedPart>,
    pub materials: Vec<String>,
    pub paints: Vec<ResolvedPaint>,
    pub bound: Vec<[f32; 3]>,
    pub(crate) program: Program,
}

impl ResolvedBody {
    pub fn new(body: &PlushBody) -> Result<Self, BodyError> {
        Self::within(body, figure_names(), &BONES)
    }

    pub(crate) fn prop(body: &PlushBody) -> Result<Self, BodyError> {
        Self::within(body, prop_names(), &["root"])
    }

    fn within(
        body: &PlushBody,
        names: Vec<(String, BodyType)>,
        bones: &[&str],
    ) -> Result<Self, BodyError> {
        let count = names.len();
        let mut scope = Scope::of(names);
        let spaces = expand_spaces(&body.spaces, bones)?;
        for s in &spaces {
            scope.bind(&s.name, BodyType::Vec3);
        }
        let lets = compiled(&body.lets, &mut scope)?;
        let parts = body
            .parts
            .iter()
            .map(|part| {
                let material = body
                    .materials
                    .iter()
                    .position(|m| *m == part.material)
                    .ok_or_else(|| BodyError::UnknownName(format!("material {}", part.material)))?;
                let d = scope.read(&part.d, BodyType::Float, "a part's `d`")?;
                let when = condition(part.when.as_deref(), &scope, "a part's `when`")?;
                Ok(ResolvedPart { material, d, when })
            })
            .collect::<Result<Vec<_>, BodyError>>()?;
        let paints = body
            .materials
            .iter()
            .map(|m| paint(body.paint.get(m), scope.clone()))
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Self {
            spaces,
            lets,
            parts,
            materials: body.materials.clone(),
            paints,
            bound: body.bound.clone(),
            program: Program::default(),
        };
        out.program = lower(&out, count, bones.len() > 1);
        Ok(out)
    }
}

fn condition(when: Option<&str>, scope: &Scope, what: &str) -> Result<Option<Formula>, BodyError> {
    when.map(|w| scope.read(w, BodyType::Bool, what))
        .transpose()
}

fn sides(sided: bool) -> &'static [Option<&'static str>] {
    if sided {
        &[Some("L"), Some("R")]
    } else {
        &[None]
    }
}

fn on(side: Option<&str>, text: &str) -> String {
    side.map_or_else(|| text.to_string(), |s| text.replace("{side}", s))
}

fn expand_spaces(
    spaces: &BTreeMap<String, PlushSpace>,
    bones: &[&str],
) -> Result<Vec<ResolvedSpace>, BodyError> {
    let mut out = Vec::new();
    for (name, space) in spaces {
        for side in sides(name.contains("{side}")) {
            let bone = on(*side, &space.bone);
            if !bones.contains(&bone.as_str()) {
                return Err(BodyError::UnknownName(format!("bone {bone}")));
            }
            out.push(ResolvedSpace {
                name: on(*side, name),
                bone,
                scale: space.scale,
            });
        }
    }
    Ok(out)
}

fn compiled(lets: &[PlushLet], scope: &mut Scope) -> Result<Vec<ResolvedLet>, BodyError> {
    let mut out = Vec::new();
    for entry in lets {
        for side in sides(entry.name.contains("{side}")) {
            let name = on(*side, &entry.name);
            let formula = scope.compile(&Expr::parse(&on(*side, &entry.expr))?)?;
            scope.bind(&name, formula.ty);
            out.push(ResolvedLet { name, formula });
        }
    }
    Ok(out)
}

fn paint(paint: Option<&PlushPaint>, mut scope: Scope) -> Result<ResolvedPaint, BodyError> {
    let empty = PlushPaint::default();
    let paint = paint.unwrap_or(&empty);
    let fields = SURFACE_FIELDS.map(|(field, ty)| scope.bind(field, ty));
    let lets = compiled(&paint.lets, &mut scope)?;
    let base = rule(None, &paint.base, None, &fields, &scope)?;
    let mut rules = Vec::new();
    for r in &paint.rules {
        for side in sides(r.sides == Some(true)) {
            rules.push(rule(r.when.as_deref(), &r.set, *side, &fields, &scope)?);
        }
    }
    Ok(ResolvedPaint { base, lets, rules })
}

fn rule(
    when: Option<&str>,
    set: &BTreeMap<String, String>,
    side: Option<&str>,
    fields: &[usize],
    scope: &Scope,
) -> Result<ResolvedRule, BodyError> {
    let when = when.map(|w| on(side, w));
    let when = condition(when.as_deref(), scope, "a rule's `when`")?;
    let mut sets = Vec::new();
    for ((field, ty), register) in SURFACE_FIELDS.iter().zip(fields) {
        if let Some(source) = set.get(*field) {
            sets.push((*register, scope.read(&on(side, source), *ty, field)?));
        }
    }
    if sets.len() != set.len() {
        let keys: Vec<&String> = set.keys().collect();
        return Err(BodyError::UnknownName(format!(
            "a surface field in {keys:?}"
        )));
    }
    Ok(ResolvedRule { when, sets })
}
