use loom_render::{Level, Mat4, Posed, Touch, Touchable, Vec3, touch};
use plush_sewn::pattern::Bone;
use plush_sewn::toy::seated;
use plush_sewn::{Fabric, Garment, Outfit, Pattern, Place, Probe, Sewn, Surface};
use plushspec::PlushRigPose;

use super::{idle, plain};
use crate::{outfits, toys};

const LEVELS: [(bool, Level); 2] = [(true, Level::Exact), (false, Level::LIVE)];
const STEP: f32 = 0.03;
const OFF: f32 = 0.03;
const REACH: f32 = 5.0;

fn named(wanted: &str) -> Pattern {
    let mut all = toys::all().into_iter();
    let found = all.find(|(name, _)| *name == wanted);
    found.map_or_else(|| unreachable!("{wanted}"), |(_, pattern)| pattern)
}

struct Actor {
    surface: Surface,
    patch: Touchable,
    name: &'static str,
    palette: Vec<Mat4>,
}

impl Actor {
    fn new(toy: &Sewn, surface: Surface, name: &'static str, pose: &PlushRigPose) -> Self {
        let patch = surface.around(name, 0.08 * toy.height());
        Self {
            patch: patch.unwrap_or_else(|| unreachable!("{name}")),
            palette: toy.palette(pose, &plain()),
            surface,
            name,
        }
    }

    fn posed(&self, place: Mat4) -> Posed {
        let posed = self.patch.pose(place, &self.palette);
        posed.unwrap_or_else(|| unreachable!("{}", self.name))
    }

    fn at(&self, posed: &Posed) -> Vec3 {
        let spot = self
            .surface
            .named(self.name)
            .and_then(|spot| posed.at(spot));
        spot.map_or(Vec3::NAN, |spot| spot.at)
    }
}

fn outermost(met: &Touch) -> f32 {
    met.tips.map_or(met.skin.gap, |tips| tips.gap)
}

fn meeting([one, other]: [&Actor; 2], level: Level) {
    let there = other.posed(Mat4::from_rotation_y(std::f32::consts::PI));
    let from = one.at(&one.posed(Mat4::IDENTITY));
    let to = other.at(&there);
    let mut told = Vec::new();
    for i in 0..=20_i8 {
        let apart = STEP * f32::from((i - 10).abs());
        let place = Mat4::from_translation(to - from - Vec3::Z * apart);
        let here = one.posed(place);
        let between = one.at(&here).distance(other.at(&there));
        assert!((between - apart).abs() < 1e-4, "{between} is not {apart}");
        let met = touch(&here, &there, REACH, level);
        let met = met.unwrap_or_else(|| unreachable!("out of reach at {apart}"));
        assert!(outermost(&met) <= met.skin.gap + 1e-4);
        assert!(
            met.skin.gap <= between + 0.006,
            "{} at {apart}",
            met.skin.gap
        );
        told.push(met);
    }
    let gaps: Vec<f32> = told.iter().map(|met| met.skin.gap).collect();
    let (coming, rest) = gaps.split_at(10);
    let (together, going) = rest.split_at(1);
    let ends = [gaps.first(), gaps.last()];
    let apart = ends.iter().all(|gap| gap.is_some_and(|gap| *gap > 0.15));
    assert!(apart, "{gaps:?}");
    let touching = together.iter().all(|gap| *gap <= 1e-4);
    assert!(touching, "they do not touch: {gaps:?}");
    let nearer = coming.is_sorted_by(|was, now| *now <= was + 0.006);
    let further = going.is_sorted_by(|was, now| was <= &(now + 0.006));
    assert!(nearer && further, "{gaps:?}");
    for (there, back) in told.iter().zip(told.iter().rev()) {
        assert_eq!(there, back, "the same place gives the same answer");
    }
}

#[test]
fn noses_of_two_toys_meet_and_part_with_one_of_them_seated() {
    let (standing, sitting) = (named("shaggy"), named("knitted"));
    let toys = [&standing, &sitting].map(Sewn::new);
    let seat = seated(&sitting.shape(), &idle(), 0.4);
    for (near, level) in LEVELS {
        let [one, other] = [(&toys[0], &idle()), (&toys[1], &seat)]
            .map(|(toy, pose)| Actor::new(toy, toy.surface(near), Place::Nose.name(), pose));
        meeting([&one, &other], level);
    }
}

#[test]
fn a_soft_foot_meets_the_shoe_of_a_seated_toy_and_leaves_it() {
    let (standing, sitting) = (named("shaggy"), named("person"));
    let boots = Outfit::default().with(Garment::boots(Fabric::LEATHER.dyed([0.3; 3])));
    let (bare, booted) = (Sewn::new(&standing), Sewn::dressed(&sitting, &boots));
    let seat = seated(&sitting.shape(), &idle(), 0.0);
    let toe = Probe::new(Bone::Foot, Vec3::ZERO, Vec3::Z);
    for (near, level) in LEVELS {
        let foot = bare.surface(near).marked("toe", toe);
        let foot = Actor::new(&bare, foot, "toe", &idle());
        let shoe = Actor::new(&booted, booted.surface(near), Place::LeftSole.name(), &seat);
        meeting([&foot, &shoe], level);
        let met = touch(
            &foot.posed(Mat4::IDENTITY),
            &shoe.posed(Mat4::from_translation(Vec3::Z * 2.0)),
            REACH,
            level,
        );
        let fur = met.and_then(|met| Some(met.skin.gap - met.tips?.gap));
        let fur = fur.unwrap_or(f32::NAN);
        assert!(fur > 0.005, "the fur of the foot is not told apart: {fur}");
        let whole = |of: &Actor, place| of.surface.touchable().pose(place, &of.palette);
        let there = Mat4::from_translation(Vec3::Z * 2.0);
        let all = whole(&foot, Mat4::IDENTITY).zip(whole(&shoe, there));
        let all = all.and_then(|(one, other)| touch(&one, &other, REACH, level));
        let patch = met.map_or(f32::NAN, |met| met.skin.gap);
        let whole = all.map_or(f32::NAN, |met| met.skin.gap);
        assert!(whole > 0.0 && whole <= patch + 0.006, "{whole} {patch}");
    }
}

#[test]
fn the_live_skin_is_near_the_exact_one_at_every_place() {
    std::thread::scope(|scope| {
        for (name, pattern) in toys::all() {
            scope.spawn(move || {
                let bare = std::iter::once(("bare", Outfit::default()));
                for (wears, outfit) in bare.chain(outfits::all()) {
                    let toy = Sewn::dressed(&pattern, &outfit);
                    let palette = toy.palette(&idle(), &plain());
                    let [near, far] = [true, false].map(|near| {
                        let surface = toy.surface(near);
                        let posed = surface.touchable().pose(Mat4::IDENTITY, &palette);
                        Place::ALL.map(|place| posed.as_ref()?.at(surface.named(place)?))
                    });
                    for ((near, far), place) in near.iter().zip(&far).zip(Place::ALL) {
                        assert_eq!(near.is_some(), far.is_some(), "{name} {wears} {place:?}");
                        let off = near.zip(*far).map(|(a, b)| a.at.distance(b.at));
                        let off = off.unwrap_or(0.0) / toy.height();
                        assert!(off < OFF, "{name} {wears} {place:?}: {off} off");
                    }
                }
            });
        }
    });
}
