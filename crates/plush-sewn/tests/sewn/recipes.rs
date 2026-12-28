use loom_render::{Coat, Root, Vec3, Vertex};
use plush_sewn::fleece::{MOST_FIBRES, POINTS};
use plush_sewn::stuff::Weave;
use plush_sewn::{Fabric, Fibres, Hard, Pelt, TooMany, Wool};

type Slip = (&'static str, fn(&mut Wool, f32));

const SLIPS: [Slip; 18] = [
    ("length", |wool, to| wool.length = to),
    ("width", |wool, to| wool.width = to),
    ("curl", |wool, to| wool.curl = to),
    ("stand", |wool, to| wool.stand = to),
    ("waves", |wool, to| wool.waves = to),
    ("tuft", |wool, to| wool.tuft = to),
    ("clump", |wool, to| wool.clump = to),
    ("lock", |wool, to| wool.lock = to),
    ("splay", |wool, to| wool.splay = to),
    ("strays", |wool, to| wool.stray[0] = to),
    ("stray", |wool, to| wool.stray[1] = to),
    ("fuzz", |wool, to| wool.fuzz = to),
    ("felted", |wool, to| wool.under[0] = to),
    ("short", |wool, to| wool.under[1] = to),
    ("red", |wool, to| wool.tint[0] = to),
    ("blue", |wool, to| wool.tint[2] = to),
    ("density", |wool, to| wool.density = to),
    ("clear", |wool, to| wool.clear = to),
];
const WRONG: [f32; 6] = [
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    -1.0,
    0.0,
    1.0e30,
];

fn square() -> [Vertex; 4] {
    [[0.0, 0.0], [0.0, 0.1], [0.1, 0.0], [0.1, 0.1]].map(|[x, z]| Vertex {
        at: [x, 0.0, z],
        normal: [0.0, 1.0, 0.0],
        uv: [0.0; 2],
        colour: [204, 82, 46, 255],
    })
}

type Live = Option<(Coat, Vec<Root>)>;

fn levels(wool: Wool, unit: f32, share: f32) -> (Result<Fibres, TooMany>, Live) {
    let corner = |x: f32, z: f32| Vec3::new(x, 0.03, z);
    let hard = Hard::new(&[[corner(0.0, 0.0), corner(0.0, 0.05), corner(0.05, 0.0)]]);
    let pelt = Pelt {
        vertices: &square(),
        indices: &[0, 1, 2, 3, 2, 1],
        fur: &[],
        hard: &hard,
        unit,
    };
    let weave = Box::leak(Box::new(Weave {
        name: "host's",
        pile: Some(wool.pile()),
        wool: Some(wool),
        ..*Fabric::LAMBSWOOL.weave()
    }));
    let live = pelt.coat(Fabric::new(weave), true);
    (pelt.fibres(&wool, share), live)
}

fn grown(wool: Wool, unit: f32) -> [usize; 2] {
    let (film, live) = levels(wool, unit, 1.0);
    let film = film.unwrap_or_default();
    for strand in film.points.chunks(POINTS) {
        let at = |&[x, y, z, _]: &[f32; 4]| Vec3::new(x, y, z);
        let root = strand.first().map_or(Vec3::NAN, at);
        let long = strand.iter().map(|point| root.distance(at(point)));
        let long = long.fold(0.0, f32::max);
        assert!(long > 5e-7, "a fibre {long} long in {wool:?}");
    }
    for &[x, y, z, thick] in &film.points {
        assert!(Vec3::new(x, y, z).is_finite(), "{x} {y} {z} of {wool:?}");
        assert!(thick.is_finite() && thick > 0.0, "{thick} in {wool:?}");
    }
    for colour in &film.colours {
        let fair = |c: &f32| (0.0..2.0).contains(c);
        assert!(colour.iter().all(fair), "{colour:?} in {wool:?}");
    }
    if let Some((coat, roots)) = &live {
        let sizes = [coat.length, coat.width, coat.wool, coat.density];
        let fair = |size: &f32| size.is_finite() && *size >= 0.0;
        assert!(sizes.iter().all(fair), "{coat:?} from {wool:?}");
        let grows = |long: f32| long > 0.0 && long <= 1.0;
        assert!(roots.iter().all(|root| grows(root.length)), "{wool:?}");
    }
    [film.colours.len(), live.map_or(0, |(_, roots)| roots.len())]
}

fn sparse() -> Wool {
    Wool {
        density: 60_000.0,
        ..Wool::LAMBSWOOL
    }
}

#[test]
fn a_wrong_number_in_a_recipe_leaves_every_fibre_whole() {
    for (name, slip) in SLIPS {
        for to in WRONG {
            let mut wool = sparse();
            slip(&mut wool, to);
            let [film, live] = grown(wool, 1.0);
            let refused = (name, to) == ("density", 1.0e30);
            let bare = to.is_nan() || to <= 0.0 || (name == "density" && to.is_infinite());
            let bare = bare && ["length", "width", "density"].contains(&name);
            assert_eq!(film == 0, bare || refused, "{name} at {to}: {film}");
            assert!(live == 0 || !bare, "{name} at {to}: {live}");
        }
    }
}

#[test]
fn a_toy_of_no_size_grows_no_wool() {
    assert!(grown(sparse(), 1.0).iter().all(|count| *count > 20));
    for unit in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(grown(sparse(), unit), [0, 0], "{unit}");
    }
}

#[test]
fn a_film_too_large_to_hold_is_refused_before_it_grows() {
    let most = f32::from(u16::try_from(MOST_FIBRES >> 16).unwrap_or(0)) * 65_536.0;
    let over = most * 1.01 / 0.01;
    for (density, share) in [
        (over, 1.0),
        (1.0e30, 1.0),
        (f32::MAX, 1.0),
        (60_000.0, over / 60_000.0),
        (60_000.0, 1.0e30),
        (60_000.0, f32::INFINITY),
        (f32::MAX, f32::MAX),
    ] {
        let wool = Wool {
            density,
            ..sparse()
        };
        let (film, _) = levels(wool, 1.0, share);
        let wanted = film.err().map(|error| error.wanted);
        assert!(wanted > Some(most), "{wanted:?} of {density} at {share}");
    }
    for share in [0.0, -1.0, f32::NAN] {
        let (film, _) = levels(sparse(), 1.0, share);
        assert_eq!(film, Ok(Fibres::default()), "a share of {share}");
    }
}

#[test]
fn a_kind_of_fibre_without_length_grows_as_locks() {
    let full = grown(sparse(), 1.0);
    let kinds: [Slip; 2] = [
        ("stray", |wool, long| wool.stray = [1.0, long]),
        ("under", |wool, long| wool.under = [0.28, long]),
    ];
    for (name, slip) in kinds {
        let mut none = sparse();
        slip(&mut none, 0.0);
        assert_eq!(grown(none, 1.0), full, "{name}");
        let mut locks = none;
        match name {
            "stray" => locks.stray[0] = 0.0,
            _ => locks.under[0] = 0.0,
        }
        assert!(levels(none, 1.0, 1.0) == levels(locks, 1.0, 1.0), "{name}");
        for long in [1.0e-30, 1.0e-8, 1.0e-7, 1.0e-6] {
            slip(&mut none, long);
            let _ = grown(none, 1.0);
        }
    }
}

#[test]
fn a_size_out_of_range_is_put_in_it_before_a_toy_is_scaled() {
    let sizes = [
        "length", "width", "tuft", "lock", "stray", "short", "clear", "density",
    ];
    for (name, slip) in SLIPS.iter().filter(|(name, _)| sizes.contains(name)) {
        let most = if *name == "density" { 1.0e12 } else { 10.0 };
        for unit in [0.5, 1.0, 2.0] {
            let of = |to: f32| {
                let mut wool = sparse();
                slip(&mut wool, to);
                levels(wool, unit, 1.0)
            };
            let edge = of(most);
            assert!(of(most * 2.0) == edge, "{name} over its range at {unit}");
            assert!(of(most * 1.0e9) == edge, "{name} far over it at {unit}");
            let within = of(most * 0.6).0 != edge.0;
            assert!(within || *name == "clear", "{name} in it at {unit}");
        }
    }
}
