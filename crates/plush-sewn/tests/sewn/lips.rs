use loom_render::Vec3;
use plush_loom::{Expression, Face, Sides, Talk};

use super::acted::{Acted, CAST, pulled, shown};
use super::solid::Solid;

const OPENS: [f32; 9] = [0.0, 0.02, 0.1, 0.2, 0.3, 0.5, 0.7, 1.0, 1.3];
const SMILES: [f32; 8] = [-1.0, -0.75, -0.5, -0.25, 0.25, 0.5, 0.75, 1.0];
fn lining(toy: &Acted) -> Option<Solid> {
    let hangs = |i: &usize| pulled(&toy.face, *i, &(89..109)) > 0.0;
    let own = toy.face.tris.iter().filter(|tri| tri.iter().any(hangs));
    let own = toy.face.only(own.copied().collect());
    own.pieces().into_iter().find(|own| own.open_edges() > 0)
}
fn columns(own: &Solid) -> Vec<Vec<usize>> {
    let at = |i: &usize| own.at.get(*i).copied().unwrap_or(Vec3::NAN);
    let mut all: Vec<usize> = (0..own.at.len()).collect();
    all.sort_by(|a, b| at(a).x.total_cmp(&at(b).x));
    let columns = all.chunks(5).map(|column| {
        let mut column = column.to_vec();
        column.sort_by(|a, b| at(b).y.total_cmp(&at(a).y));
        column
    });
    columns.collect()
}

struct Mouth<'a> {
    toy: &'a Acted,
    own: Solid,
    columns: Vec<Vec<usize>>,
}

impl<'a> Mouth<'a> {
    fn of(toy: &'a Acted) -> Option<Self> {
        let own = lining(toy)?;
        assert_eq!(own.at.len(), 65, "{}", toy.name);
        Some(Self {
            columns: columns(&own),
            toy,
            own,
        })
    }
    fn turned(&self, at: &[Vec3]) -> Vec<bool> {
        let own = self.own.tris.iter().map(|tri| {
            let [a, b, c] = tri.map(|i| at.get(i).copied().unwrap_or(Vec3::NAN));
            (b - a).cross(c - a).z
        });
        own.map(|z| z < 0.0).collect()
    }

    fn keeps_its_order(&self, face: Face) {
        let name = self.toy.name;
        let pose = |face| shown(&self.toy.sewn, &self.own, face);
        let now = pose(face);
        for column in &self.columns {
            let high = |i: &usize| now.get(*i).map_or(f32::NAN, |p| p.y);
            let falls = column.windows(2).all(|pair| match pair {
                [above, below] => high(below) < high(above) + 1e-6,
                _ => false,
            });
            assert!(falls, "{name}: a row over the one above it, {face:?}");
        }
        let plain = Face {
            smile: Sides::default(),
            ..face
        };
        let (rest, was) = (self.turned(&self.own.at), self.turned(&pose(plain)));
        for ((now, was), rest) in self.turned(&now).iter().zip(was).zip(rest) {
            assert!(*now == rest || was != rest, "{name}: turned over, {face:?}");
        }
    }
}

fn faces() -> Vec<Face> {
    let of = |smile: Sides, open: f32| Face {
        open,
        smile,
        ..Face::default()
    };
    let mut all: Vec<Face> = Vec::new();
    for open in OPENS {
        all.extend(SMILES.map(|smile| of(Sides::both(smile), open)));
        let sides = |left, right| of(Sides { left, right }, open);
        all.extend([sides(-0.5, 0.0), sides(1.0, -1.0)]);
    }
    let moods = [
        Expression::Happy,
        Expression::Sad,
        Expression::Angry,
        Expression::Surprised,
    ];
    all.extend(moods.map(Expression::face));
    let plead = (1..20_u8).map(|i| Talk::Plead.face(Face::default(), f32::from(i) / 20.0));
    all.extend(plead);
    all
}

#[test]
fn a_mouth_never_folds_over_however_smile_and_open_are_set_together() {
    let mouths: Vec<Mouth> = CAST.iter().filter_map(Mouth::of).collect();
    assert_eq!(mouths.len(), 7);
    for mouth in &mouths {
        for face in faces() {
            mouth.keeps_its_order(face);
        }
    }
}

#[test]
fn a_wide_mouth_that_opens_little_does_not_fold_over_either() {
    let wide = CAST.iter().find(|toy| toy.name == "wide");
    let Some(toy) = wide else { return };
    let mut pattern = toy.pattern.clone();
    if let Some(mouth) = &mut pattern.face.mouth {
        mouth.open = 0.03;
    }
    let toy = Acted::of("shallow", &pattern);
    let mouth = Mouth::of(&toy);
    assert!(mouth.is_some());
    for face in faces() {
        if let Some(mouth) = &mouth {
            mouth.keeps_its_order(face);
        }
    }
}
