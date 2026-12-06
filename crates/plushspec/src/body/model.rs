use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A named coordinate space: `inverse(bone) · p / scale` (BODY.md §3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushSpace {
    pub bone: String,
    #[serde(default)]
    pub scale: Option<f32>,
}

/// One `[name, expression]` entry of a `let` list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "(String, String)", into = "(String, String)")]
pub struct PlushLet {
    pub name: String,
    pub expr: String,
}

impl From<(String, String)> for PlushLet {
    fn from((name, expr): (String, String)) -> Self {
        Self { name, expr }
    }
}

impl From<PlushLet> for (String, String) {
    fn from(entry: PlushLet) -> Self {
        (entry.name, entry.expr)
    }
}

/// A part of the figure: a distance, its material and an optional condition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushPart {
    pub material: String,
    pub d: String,
    #[serde(default)]
    pub when: Option<String>,
    #[serde(default)]
    pub layer: Option<f32>,
}

/// One paint rule: when `when` holds, set the named surface fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlushPaintRule {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
    #[serde(default)]
    pub sides: Option<bool>,
    pub set: BTreeMap<String, String>,
}

/// A material's paint: base fields, lets and ordered rules (BODY.md §4).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlushPaint {
    #[serde(default)]
    pub base: BTreeMap<String, String>,
    #[serde(default, rename = "let")]
    pub lets: Vec<PlushLet>,
    #[serde(default)]
    pub rules: Vec<PlushPaintRule>,
}

/// A recipe's body: spaces, lets, parts, materials, paint and extra bound points.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlushBody {
    #[serde(default)]
    pub spaces: BTreeMap<String, PlushSpace>,
    #[serde(default, rename = "let")]
    pub lets: Vec<PlushLet>,
    #[serde(default)]
    pub parts: Vec<PlushPart>,
    #[serde(default)]
    pub materials: Vec<String>,
    #[serde(default)]
    pub paint: BTreeMap<String, PlushPaint>,
    #[serde(default)]
    pub bound: Vec<[f32; 3]>,
}

impl PlushBody {
    /// This body with `extra` layered on top (BODY.md §5): lets and rules replace by name.
    #[must_use]
    pub fn merged(&self, extra: &Self) -> Self {
        let mut out = self.clone();
        for (name, space) in &extra.spaces {
            out.spaces.insert(name.clone(), space.clone());
        }
        for entry in &extra.lets {
            if let Some(slot) = out.lets.iter_mut().find(|e| e.name == entry.name) {
                slot.clone_from(entry);
            } else {
                out.lets.push(entry.clone());
            }
        }
        let mut next: f32 = 0.0;
        let mut layered: Vec<(f32, PlushPart)> = Vec::new();
        for part in &out.parts {
            layered.push((part.layer.unwrap_or(next * 10.0), part.clone()));
            next += 1.0;
        }
        layered.extend(
            extra
                .parts
                .iter()
                .map(|p| (p.layer.unwrap_or(1e9), p.clone())),
        );
        layered.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.parts = layered.into_iter().map(|(_, p)| p).collect();
        for m in &extra.materials {
            if !out.materials.contains(m) {
                out.materials.push(m.clone());
            }
        }
        out.bound.extend(extra.bound.iter().copied());
        for (material, paint) in &extra.paint {
            let merged = out
                .paint
                .get(material)
                .map_or_else(|| paint.clone(), |p| p.merged(paint));
            out.paint.insert(material.clone(), merged);
        }
        out
    }
}

impl PlushPaint {
    fn merged(&self, extra: &Self) -> Self {
        let mut rules = self.rules.clone();
        for rule in &extra.rules {
            let slot = rule
                .name
                .as_ref()
                .and_then(|n| rules.iter_mut().find(|r| r.name.as_ref() == Some(n)));
            if let Some(slot) = slot {
                slot.clone_from(rule);
            } else {
                rules.push(rule.clone());
            }
        }
        let mut base = self.base.clone();
        base.extend(extra.base.iter().map(|(k, v)| (k.clone(), v.clone())));
        let mut lets = self.lets.clone();
        lets.extend(extra.lets.iter().cloned());
        Self { base, lets, rules }
    }
}
