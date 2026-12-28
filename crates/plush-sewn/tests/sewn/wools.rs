use loom_render::{Level, Mat4, Touchable, Vec3, touch};
use plush_sewn::fleece::POINTS;
use plush_sewn::pattern::{Bone, Build, Snout};
use plush_sewn::{Fabric, Fibres, Hard, Pelt, Place, Probe, Sewn, SewnMesh, Surface, Wool};

use super::places::at_rest;

const DYE: [f32; 3] = [0.80, 0.32, 0.18];
const FAR: f32 = 0.25;

fn toy(fabric: Fabric) -> Sewn {
    toy_with(fabric, true)
}

fn toy_with(fabric: Fabric, nose: bool) -> Sewn {
    let mut pattern = Build::default()
        .pattern(fabric.dyed(DYE))
        .snout(&Snout::default());
    (pattern.face.brow, pattern.face.mouth) = (None, None);
    if let Some(nose) = &mut pattern.face.nose {
        nose.stuff = Fabric::LEATHER.dyed([0.02; 3]);
    }
    pattern.face.nose = pattern.face.nose.filter(|_| nose);
    Sewn::new(&pattern)
}

fn film(toy: &Sewn, share: f32) -> Vec<Fibres> {
    toy.fibres(share).unwrap_or_default()
}

fn corner(mesh: &SewnMesh, corner: u32) -> Vec3 {
    let vertex = usize::try_from(corner)
        .ok()
        .and_then(|i| mesh.vertices.get(i));
    vertex.map_or(Vec3::NAN, |vertex| vertex.at.into())
}

fn beads(toy: &Sewn, near: bool) -> Hard {
    let nose = toy
        .meshes(true)
        .iter()
        .any(|mesh| mesh.fabric == Fabric::LEATHER);
    let part = |mesh: &&SewnMesh| match mesh.fabric {
        own if [Fabric::GLOSS, Fabric::LEATHER].contains(&own) => true,
        own => !near && own == Fabric::FELT,
    };
    let parts: Vec<_> = toy.meshes(near).iter().filter(part).collect();
    let wanted = if near && nose { 2 } else { 1 };
    assert_eq!(parts.len(), wanted, "eyes and any nose, one mesh from afar");
    let tris = parts.into_iter().flat_map(|mesh| {
        let (tris, _) = mesh.indices.as_chunks::<3>();
        tris.iter().map(|tri| tri.map(|i| corner(mesh, i)))
    });
    Hard::new(&tris.collect::<Vec<_>>())
}

fn clear(toy: &Sewn) -> f32 {
    let wool = |mesh: &&SewnMesh| mesh.fabric == Fabric::LAMBSWOOL;
    let mesh = toy.meshes(true).iter().find(wool);
    let coat = mesh.and_then(|mesh| mesh.coat.as_ref());
    let unit = coat.map(|(coat, _)| coat.length / Wool::LAMBSWOOL.length);
    Wool::LAMBSWOOL.clear * unit.unwrap_or(f32::NAN)
}

fn strands(fibres: &Fibres) -> impl Iterator<Item = Vec<(Vec3, f32)>> {
    let place = |&[x, y, z, thick]: &[f32; 4]| (Vec3::new(x, y, z), thick);
    let strands = fibres.points.chunks(POINTS);
    strands.map(move |strand| strand.iter().map(place).collect())
}

fn mean(colours: impl Iterator<Item = [f32; 3]>) -> Vec3 {
    let (sum, count) = colours.fold((Vec3::ZERO, 0.0), |(sum, count), colour| {
        (sum + Vec3::from(colour), count + 1.0)
    });
    sum / count
}

#[test]
fn one_recipe_and_seed_grow_the_same_fibres() {
    let once = toy(Fabric::LAMBSWOOL);
    let fibres = film(&once, 0.01);
    assert_eq!(fibres.len(), 1);
    for grown in &fibres {
        assert!(grown.colours.len() > 1_000);
        assert_eq!(grown.points.len(), grown.colours.len() * POINTS);
    }
    assert_eq!(fibres, film(&toy(Fabric::LAMBSWOOL), 0.01));

    let mesh = once.meshes(true).iter().max_by_key(|mesh| mesh.triangles());
    let grown = mesh.map(|mesh| {
        let pelt = Pelt {
            vertices: &mesh.vertices,
            indices: &mesh.indices,
            fur: &mesh.fur,
            hard: &Hard::default(),
            unit: 1.0,
        };
        [1, 1, 2].map(|seed| {
            pelt.fibres(
                &Wool {
                    seed,
                    ..Wool::LAMBSWOOL
                },
                0.01,
            )
        })
    });
    assert!(grown.is_some_and(|[one, again, other]| one == again && one != other));
}

#[test]
fn a_film_grows_more_and_finer_fibres_in_the_tufts_of_the_live_coat() {
    let (toy, recipe) = (toy(Fabric::LAMBSWOOL), Wool::LAMBSWOOL);
    let film = film(&toy, 0.1);
    let coats = toy
        .meshes(true)
        .iter()
        .filter(|m| m.fabric == Fabric::LAMBSWOOL);
    let mut seen = 0;
    for ((coat, roots), film) in coats.filter_map(|m| m.coat.as_ref()).zip(&film) {
        assert!(film.colours.len() > roots.len(), "a tenth outnumbers them");
        assert!(coat.width > 4.0 * recipe.width);
        assert_eq!(coat.seed, recipe.seed);
        let [live, own] = [coat.length / coat.wool, recipe.length / recipe.tuft];
        assert!((live - own).abs() < 1e-4, "{live} and {own}");
        let live = roots.iter().map(|root| {
            let [r, g, b, _] = root.colour.map(|c| f32::from(c) / 255.0);
            [r, g, b]
        });
        let share = mean(film.colours.iter().copied()) / mean(live);
        assert!((share - 1.0).abs().max_element() < 0.05, "{share}");
        seen += 1;
    }
    assert_eq!(seen, 1);
}

#[test]
fn no_fibre_of_a_film_crosses_an_eye_or_a_nose() {
    let toy = toy(Fabric::LAMBSWOOL);
    let (hard, clear) = (beads(&toy, true), clear(&toy));
    let (mut long, mut short) = (0, 0);
    for strand in film(&toy, 0.1).iter().flat_map(strands) {
        let root = strand.first().map_or(FAR, |(at, _)| hard.off(*at, FAR));
        if root >= FAR {
            continue;
        }
        let least = clear.min(root * 0.75) - 1e-4;
        let round = strand.iter().map(|(at, thick)| hard.off(*at, FAR) - thick);
        let near = round.fold(FAR, f32::min);
        assert!(near >= least, "{near} from a part, rooted at {root}");
        long += i32::from(root >= clear);
        short += i32::from(root < clear);
    }
    assert!(
        long > 1_000 && short > 100,
        "{long} and {short} fibres near"
    );
}

fn short_round(toy: &Sewn, close: bool) -> usize {
    let (hard, clear) = (beads(toy, close), clear(toy));
    let mut near = 0;
    let wool = |mesh: &&SewnMesh| mesh.fabric == Fabric::LAMBSWOOL;
    for mesh in toy.meshes(close).iter().filter(wool) {
        let fibres = mesh
            .coat
            .iter()
            .flat_map(|(c, r)| r.iter().map(move |r| (c, r)));
        for (coat, root) in fibres {
            let [first, second, third] = root.corners.map(|i| corner(mesh, i));
            let [on, over] = root.share;
            let at = first * (1.0 - on - over) + second * on + third * over;
            let off = hard.off(at, FAR);
            let room = (off * 0.25).max(off - clear);
            let long = 0.8 * coat.length * root.length;
            assert!(off >= FAR || long <= room + 1e-5, "{long} long, {off} off");
            near += usize::from(off < clear);
        }
    }
    near
}

#[test]
fn a_live_coat_is_short_round_an_eye_and_a_nose() {
    let toy = toy(Fabric::LAMBSWOOL);
    for (close, most) in [(true, 100), (false, 20)] {
        let near = short_round(&toy, close);
        assert!(near > most, "{near} fibres near, close by: {close}");
    }
    assert!(
        film(&self::toy(Fabric::SHAGGY), 1.0).is_empty(),
        "no recipe"
    );
}

fn pile(surface: &Surface, name: &str) -> f32 {
    let still = |thing: &Touchable| thing.pose(Mat4::IDENTITY, &[]);
    let patch = surface.around(name, 0.005).and_then(|patch| still(&patch));
    let tall = patch.zip(surface.named(name)).and_then(|(patch, spot)| {
        let end = patch.at(spot)?;
        let ball = Touchable::hull(&[end.at + end.faces * 0.10], &[[0; 3]], 0.01);
        let met = touch(&patch, &still(&ball)?, 1.0, Level::Exact)?;
        Some(met.skin.gap - met.tips?.gap)
    });
    tall.unwrap_or(f32::NAN)
}

fn beside(surface: &Surface, [x, y]: [f32; 2]) -> Surface {
    let rig = Build::default().pattern(Fabric::FELT.dyed(DYE)).rig;
    let head = Vec3::from(rig.hips) + Vec3::from(rig.head);
    let probe = Probe::new(
        Bone::Head,
        (Vec3::new(x, y, 0.0) - head).with_z(0.0),
        Vec3::Z,
    );
    surface.clone().marked("aside", probe)
}

#[test]
fn a_touch_meets_a_wool_as_short_as_it_is_drawn_round_a_hard_part() {
    let by_nose = [[0.07, 1.31], [0.0, 1.335]];
    let by_eye = [[0.10, 1.335], [0.10, 1.41], [0.25, 1.41]];
    for (nose, spots) in [(true, &by_nose[..]), (false, &by_eye)] {
        let toy = toy_with(Fabric::LAMBSWOOL, nose);
        let clear = clear(&toy);
        let long = 0.8 * clear * Wool::LAMBSWOOL.length / Wool::LAMBSWOOL.clear;
        for near in [true, false] {
            let (surface, hard) = (toy.surface(near), beads(&toy, near));
            let whole = pile(&surface, Place::Belly.name());
            assert!(whole > 0.012, "near={near}: {whole} tall on the belly");
            for spot in spots {
                let surface = beside(&surface, *spot);
                let off = hard.off(at_rest(&surface, "aside"), FAR);
                let room = (off * 0.25).max(off - clear);
                assert!(room < long * 0.7, "{off} off at {spot:?}");
                let (short, right) = (pile(&surface, "aside"), whole * room / long);
                let told = format!("near={near} at {spot:?}, nose: {nose}");
                let wrong = (short - right).abs();
                assert!(wrong < 0.0025, "{told}: {short} tall and not {right}");
            }
        }
    }
}

#[test]
fn a_film_of_a_toy_too_large_to_hold_is_refused() {
    let toy = toy(Fabric::BOILED);
    for share in [100.0, 1.0e30, f32::INFINITY] {
        assert!(toy.fibres(share).is_err(), "a share of {share}");
    }
}
