use loom_render::{Coat, Root, Vec3, Vertex};
use plush_sewn::fleece::POINTS;
use plush_sewn::stuff::{Pile, Weave};
use plush_sewn::{Fabric, Fibres, Hard, Pelt, Wool};

const WHITE: [u8; 4] = [255; 4];
const HEIGHTS: [f32; 9] = [
    0.03, 0.0599, 0.0601, 0.063, 0.07, 0.0799, 0.0801, 0.085, 0.09,
];

#[derive(Default)]
struct Swatch {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    fur: Vec<f32>,
}

impl Swatch {
    fn new(wide: f32, colour: [u8; 4], fur: f32) -> Self {
        let mut own = Self::default();
        own.sew([Vec3::ZERO, Vec3::Z * wide, Vec3::X * wide], colour, fur);
        let far = Vec3::new(wide, 0.0, wide);
        own.sew([far, Vec3::X * wide, Vec3::Z * wide], colour, fur);
        own
    }

    fn sew(&mut self, corners: [Vec3; 3], colour: [u8; 4], fur: f32) {
        for at in corners {
            self.indices.extend(u32::try_from(self.vertices.len()));
            self.fur.push(fur);
            self.vertices.push(Vertex {
                at: at.to_array(),
                normal: [0.0, 1.0, 0.0],
                uv: [0.0; 2],
                colour,
            });
        }
    }

    fn pelt<'a>(&'a self, hard: &'a Hard) -> Pelt<'a> {
        Pelt {
            vertices: &self.vertices,
            indices: &self.indices,
            fur: &self.fur,
            hard,
            unit: 1.0,
        }
    }

    fn fibres(&self, wool: &Wool) -> Fibres {
        let grown = self.pelt(&Hard::default()).fibres(wool, 1.0);
        grown.unwrap_or_default()
    }
}

fn lid(height: f32) -> Hard {
    let corner = |x, z| Vec3::new(x, height, z);
    Hard::new(&[[corner(-9.0, -9.0), corner(-9.0, 30.0), corner(30.0, -9.0)]])
}

fn strands(fibres: &Fibres) -> impl Iterator<Item = (Vec3, &[[f32; 4]])> {
    let strands = fibres.points.chunks(POINTS);
    strands.filter_map(|strand| {
        let &[x, y, z, _] = strand.first()?;
        Some((Vec3::new(x, y, z), strand))
    })
}

pub fn rooted(coat: Option<&(Coat, Vec<Root>)>) -> impl Iterator<Item = (&Coat, &Root)> {
    let all = coat.into_iter();
    all.flat_map(|(coat, roots)| roots.iter().map(move |root| (coat, root)))
}

pub fn light(root: &Root) -> [f32; 3] {
    let [r, g, b, _] = root.colour.map(|c| f32::from(c) / 255.0);
    [r, g, b]
}

pub fn mean(colours: impl Iterator<Item = [f32; 3]>) -> Vec3 {
    let (sum, count) = colours.fold((Vec3::ZERO, 0.0), |(sum, count), colour| {
        (sum + Vec3::from(colour), count + 1.0)
    });
    sum / count
}

const BRISTLE: Weave = Weave {
    name: "bristle",
    pile: Some(Pile {
        length: 0.030,
        width: 0.001,
        curl: 0.0,
        lean: 0.0,
        density: 40_000.0,
        wool: 0.0,
        clear: 0.010,
    }),
    ..*Fabric::SHAGGY.weave()
};

#[test]
fn a_straight_live_fibre_keeps_its_whole_length_clear() {
    let (skin, height) = (Swatch::new(0.2, WHITE, 1.0), 0.035);
    let hard = lid(height);
    let coat = skin.pelt(&hard).coat(Fabric::new(&BRISTLE), true);
    let mut seen = 0;
    for (coat, root) in rooted(coat.as_ref()) {
        let gap = height - coat.length * root.length;
        assert!((0.010..0.012).contains(&gap), "{gap} from the part");
        seen += 1;
    }
    assert!(seen > 1_000, "{seen} fibres");
}

#[test]
fn a_flattened_film_fibre_moves_less_all_along() {
    let wool = Wool {
        density: 50_000.0,
        ..Wool::LAMBSWOOL
    };
    let full = Swatch::new(0.2, WHITE, 1.0).fibres(&wool);
    for growth in [0.06, 0.5] {
        let flat = Swatch::new(0.2, WHITE, growth).fibres(&wool);
        assert_eq!(flat.points.len(), full.points.len());
        assert!(flat.colours.len() > 1_000);
        for ((root, flat), (_, full)) in strands(&flat).zip(strands(&full)) {
            for (&[x, y, z, _], &[far_x, far_y, far_z, _]) in flat.iter().zip(full) {
                let own = Vec3::new(x, y, z) - root;
                let want = (Vec3::new(far_x, far_y, far_z) - root) * growth;
                assert!(own.distance(want) < 1e-6, "{own} at {growth}, not {want}");
            }
        }
    }
}

#[test]
fn a_round_film_fibre_stays_out_of_a_hard_part() {
    let clear = Wool::LAMBSWOOL.clear;
    for growth in [0.06, 1.0] {
        let skin = Swatch::new(0.1, WHITE, growth);
        for height in [0.000_05, 0.002].into_iter().chain(HEIGHTS) {
            let hard = lid(height);
            let fibres = skin.pelt(&hard).fibres(&Wool::LAMBSWOOL, 1.0);
            let fibres = fibres.unwrap_or_default();
            assert!(fibres.colours.len() > 3_000);
            let least = clear.min(height * 0.75) - 1e-6;
            for &[_, y, _, thick] in &fibres.points {
                let gap = height - y - thick;
                assert!(gap >= least, "{gap} from a part {height} off");
                assert!(thick > 0.0, "{thick} thick");
            }
        }
    }
}

fn longest(strand: &[[f32; 4]], root: Vec3) -> f32 {
    let off = |&[x, y, z, _]: &[f32; 4]| root.distance(Vec3::new(x, y, z));
    strand.iter().map(off).fold(0.0, f32::max)
}

#[test]
fn a_live_fibre_keeps_clear_or_three_quarters_of_its_own_distance() {
    let skin = Swatch::new(0.2, WHITE, 1.0);
    let clear = Wool::LAMBSWOOL.clear;
    for height in HEIGHTS {
        let hard = lid(height);
        let coat = skin.pelt(&hard).coat(Fabric::LAMBSWOOL, true);
        let most = (height * 0.25).max(height - clear);
        let mut roots = 0;
        for (coat, root) in rooted(coat.as_ref()) {
            let long = 0.8 * coat.length * root.length;
            assert!(long <= most + 1e-6, "{long} long, {height} off");
            roots += 1;
        }
        assert!(roots > 100, "{roots} fibres, {height} off");
    }
}

#[test]
fn no_fibre_is_shorter_for_a_root_farther_off() {
    let wool = Wool {
        density: 30_000.0,
        ..Wool::LAMBSWOOL
    };
    let skin = Swatch::new(0.2, WHITE, 1.0);
    let none = Hard::default();
    let whole = skin.pelt(&none).coat(Fabric::LAMBSWOOL, true);
    let slots: Vec<_> = whole.iter().flat_map(|(_, roots)| roots).collect();
    let (mut film, mut live) = (Vec::new(), vec![0.0; slots.len()]);
    for step in 1..=130_u8 {
        let height = 0.001 * f32::from(step) + 1e-5;
        let hard = lid(height);
        let pelt = skin.pelt(&hard);
        let fibres = pelt.fibres(&wool, 1.0).unwrap_or_default();
        let now: Vec<f32> = strands(&fibres).map(|(at, own)| longest(own, at)).collect();
        assert!(now.len() > 1_000, "{} fibres", now.len());
        let grows = |(was, now): (&f32, &f32)| *now >= was - 1e-6;
        assert!(film.iter().zip(&now).all(grows), "a film's at {height}");
        film = now;

        let coat = pelt.coat(Fabric::LAMBSWOOL, true);
        let mut roots = coat.iter().flat_map(|(_, roots)| roots).peekable();
        let now: Vec<f32> = slots
            .iter()
            .map(|slot| {
                let own = |root: &&Root| (root.corners, root.share) == (slot.corners, slot.share);
                roots.next_if(own).map_or(0.0, |root| root.length)
            })
            .collect();
        assert!(roots.next().is_none(), "a root of no known place");
        assert!(live.iter().zip(&now).all(grows), "a live one at {height}");
        live = now;
    }
    let full = skin.fibres(&wool);
    let full = strands(&full).map(|(at, own)| longest(own, at));
    let near = |(own, full): (&f32, f32)| (own - full).abs() < 1e-6;
    assert!(film.iter().zip(full).all(near), "whole far from the part");
    let full = slots.iter().map(|root| root.length);
    assert!(live.iter().zip(full).all(near), "whole far from the part");
}

#[test]
fn bare_skin_takes_no_fibres_from_the_rest() {
    let mut skin = Swatch::new(0.01, WHITE, 1.0);
    let wool = Wool {
        density: 15_000.0,
        ..Wool::LAMBSWOOL
    };
    let alone = skin.fibres(&wool);
    assert_eq!(alone.colours.len(), 1);
    let dense = Wool {
        density: 3.0e7,
        ..wool
    };
    let crowd = skin.fibres(&dense);
    skin.sew([Vec3::ZERO, Vec3::X * 2.0, Vec3::Z], WHITE, 0.0);
    assert!(skin.fibres(&wool) == alone, "the one fibre");
    assert!(skin.fibres(&dense) == crowd, "a crowd");
}

#[test]
fn a_film_too_large_for_one_pass_loses_no_fibre() {
    let skin = Swatch::new(1.0, WHITE, 1.0);
    let wool = Wool {
        density: 262_145.0,
        ..Wool::BOILED
    };
    assert_eq!(skin.fibres(&wool).colours.len(), 262_145);
}

#[test]
fn a_dye_is_the_same_in_a_film_and_live() {
    let dyes = [
        WHITE,
        [255, 240, 205, 255],
        [205, 225, 255, 255],
        [204, 82, 46, 255],
        [30, 20, 12, 255],
        [9, 3, 1, 255],
        [2, 1, 1, 255],
        [1, 1, 3, 255],
        [0, 0, 0, 255],
    ];
    for fabric in [Fabric::LAMBSWOOL, Fabric::BOILED] {
        for dye in dyes {
            let skin = Swatch::new(0.3, dye, 1.0);
            let coat = skin.pelt(&Hard::default()).coat(fabric, true);
            let live = coat.iter().flat_map(|(_, roots)| roots).map(light);
            let wool = fabric.weave().wool.unwrap_or(Wool::LAMBSWOOL);
            let film = skin.fibres(&wool);
            let (film, live) = (mean(film.colours.iter().copied()), mean(live));
            let near = (film - live).abs().cmple(live * 0.05).all();
            let name = fabric.weave().name;
            assert!(near, "{name} in {dye:?}: {film} in a film, {live} live");
        }
    }
}
