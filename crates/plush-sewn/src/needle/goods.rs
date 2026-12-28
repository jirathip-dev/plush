use std::collections::BTreeMap;

use loom_render::{Coat, Root, Skin, Vec3, Vertex};

use crate::count::{blend, index, slot, step};
use crate::fleece::{Hard, Pelt};
use crate::needle::chart::Chart;
use crate::needle::sheet::{Sheet, Tri};
use crate::stuff::{Fabric, Stuff};

/// One fabric's share of a finished figure: a skinned mesh in the rest pose and the fibres on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SewnMesh {
    pub fabric: Fabric,
    pub vertices: Vec<Vertex>,
    pub skins: Vec<Skin>,
    pub indices: Vec<u32>,
    /// How long the fibres stand at each vertex, 0 bare to 1 full.
    pub fur: Vec<f32>,
    pub coat: Option<(Coat, Vec<Root>)>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Goods {
    pub(crate) by: BTreeMap<Fabric, SewnMesh>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Corner {
    pub(crate) at: Vec3,
    pub(crate) normal: Vec3,
    pub(crate) uv: [f32; 2],
    pub(crate) colour: [f32; 3],
    pub(crate) fur: f32,
}

fn byte(unit: f32) -> u8 {
    u8::try_from(crate::count::whole(unit.clamp(0.0, 1.0) * 255.0 + 0.5, 255)).unwrap_or(u8::MAX)
}

impl SewnMesh {
    pub(crate) fn push(&mut self, corner: Corner, skin: Skin) -> u32 {
        let [r, g, b] = corner.colour.map(byte);
        let new = index(self.vertices.len());
        self.vertices.push(Vertex {
            at: corner.at.to_array(),
            normal: corner.normal.normalize_or(Vec3::Y).to_array(),
            uv: corner.uv,
            colour: [r, g, b, 255],
        });
        self.skins.push(skin);
        self.fur.push(corner.fur.clamp(0.0, 1.0));
        new
    }

    #[must_use]
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub(crate) fn faces(&self) -> impl Iterator<Item = [Vec3; 3]> {
        let (faces, _) = self.indices.as_chunks::<3>();
        faces.iter().map(|corners| {
            let vertices = corners.map(|corner| self.vertices.get(slot(corner)));
            vertices.map(|vertex| vertex.map_or(Vec3::ZERO, |vertex| vertex.at.into()))
        })
    }

    pub(crate) fn pelt<'a>(&'a self, hard: &'a Hard, unit: f32) -> Pelt<'a> {
        Pelt {
            vertices: &self.vertices,
            indices: &self.indices,
            fur: &self.fur,
            hard,
            unit,
        }
    }
}

pub(crate) struct Finish<'a> {
    pub(crate) charts: &'a [Chart],
    pub(crate) unit: f32,
    pub(crate) paint: &'a dyn Fn(Vec3, &Tri) -> [f32; 3],
    pub(crate) fur: &'a dyn Fn(Vec3) -> f32,
    pub(crate) skin: &'a dyn Fn(Vec3, Vec3) -> Skin,
}

type Class = (usize, usize, [u32; 3], Fabric);

impl Goods {
    pub(crate) fn of(&mut self, fabric: Fabric) -> &mut SewnMesh {
        self.by.entry(fabric).or_insert_with(|| SewnMesh {
            fabric,
            ..SewnMesh::default()
        })
    }

    pub(crate) fn add(&mut self, sheet: &Sheet, finish: &Finish) {
        let mut known: BTreeMap<(u32, Class, i8), u32> = BTreeMap::new();
        let mut skins: BTreeMap<u32, (Skin, f32)> = BTreeMap::new();
        for tri in &sheet.tris {
            let Stuff { fabric, colour } = tri.stuff;
            let class = (tri.chart, tri.rank, colour.map(f32::to_bits), fabric);
            let chart = finish.charts.get(tri.chart);
            let uvs = tri.corners.map(|corner| {
                let place = sheet.place(corner);
                chart.map_or(([0.0; 2], 0.0), |chart| {
                    let (uv, around) = chart.uv(fabric, finish.unit, place);
                    (uv.to_array(), around)
                })
            });
            let most = uvs.iter().fold(f32::MIN, |most, (uv, _)| most.max(uv[0]));
            let mesh = self.of(fabric);
            for (corner, ([u, v], around)) in tri.corners.into_iter().zip(uvs) {
                let turned = around > 0.0 && most - u > around * 0.5;
                let new = *known
                    .entry((corner, class, i8::from(turned)))
                    .or_insert_with(|| {
                        let at = sheet.place(corner);
                        let (skin, fur) = *skins.entry(corner).or_insert_with(|| {
                            ((finish.skin)(at, sheet.facing(corner)), (finish.fur)(at))
                        });
                        let shade = sheet.shade.get(slot(corner)).copied().unwrap_or(1.0);
                        let own = Corner {
                            at,
                            normal: sheet.facing(corner),
                            uv: [if turned { u + around } else { u }, v],
                            colour: (finish.paint)(at, tri).map(|c| c * shade),
                            fur,
                        };
                        mesh.push(own, skin)
                    });
                mesh.indices.push(new);
            }
        }
    }

    pub(crate) fn triangles(&self) -> usize {
        self.by.values().map(SewnMesh::triangles).sum()
    }

    pub(crate) fn join(&mut self, other: Self) {
        for (fabric, more) in other.by {
            let mesh = self.of(fabric);
            let first = index(mesh.vertices.len());
            mesh.vertices.extend(more.vertices);
            mesh.skins.extend(more.skins);
            mesh.fur.extend(more.fur);
            mesh.indices.extend(more.indices.iter().map(|i| i + first));
        }
    }
}

pub(crate) fn dyed(under: [f32; 3], over: [f32; 3], d: f32, soft: f32) -> [f32; 3] {
    blend(under, over, step(soft.max(1e-4), -soft.max(1e-4), d))
}
