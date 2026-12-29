use loom_render::{Around, Fibres, Mat4, Vec3};
use plush_sewn::pattern::Build;
use plush_sewn::{Bent, Fabric, Follower, Sewn};
use plushspec::{SoftFrame, SoftLate, SoftMark, SoftMotion, SoftPlace};

use super::pressed::SECONDS;
use super::{idle, plain};

const SHARE: f32 = 0.002;

struct Seen {
    toy: Sewn,
    follower: Follower,
}

type Colours = Vec<[f32; 3]>;

impl Seen {
    fn new() -> Self {
        let toy = Sewn::new(&Build::default().pattern(Fabric::LAMBSWOOL.dyed([0.8, 0.5, 0.3])));
        let motion = SoftMotion::new("vast", SECONDS, 0.1);
        let motion = motion.unwrap_or_else(|e| unreachable!("{e}"));
        let follower = toy.follower(&motion, true);
        Self { toy, follower }
    }

    fn bent(&self, marks: Vec<SoftMark>) -> Bent {
        let frame = SoftFrame {
            marks,
            ..SoftFrame::default()
        };
        self.follower.bent(&self.toy, &frame, &idle(), &plain())
    }

    fn film(&self, marks: Vec<SoftMark>) -> (Vec<[f32; 4]>, Colours) {
        let grown = self.follower.fibres(&self.toy, &self.bent(marks), SHARE);
        let grown = grown.unwrap_or_else(|e| unreachable!("{e}"));
        let points = grown.iter().flat_map(|own| own.points.iter().copied());
        let colours = grown.iter().flat_map(|own| own.colours.iter().copied());
        (points.collect(), colours.collect())
    }

    fn live(&self, marks: Vec<SoftMark>) -> (Vec<[f32; 4]>, Colours) {
        let bent = self.bent(marks);
        let around = Around {
            worn: &bent.worn,
            ..Around::default()
        };
        let (mut points, mut colours) = (Vec::new(), Vec::new());
        for mesh in self.toy.meshes(true) {
            let Some((coat, roots)) = &mesh.coat else {
                continue;
            };
            let some: Vec<_> = roots.iter().step_by(97).copied().collect();
            let own = Fibres::from(*coat).curves(&mesh.vertices, &some, &around);
            points.extend(own.points);
            colours.extend(own.colours);
        }
        (points, colours)
    }
}

fn mark(way: Vec3, far: f32, radius: f32, pressed: f32, wet: f32) -> SoftMark {
    SoftMark {
        at: (way * far).to_array(),
        radius,
        pressed,
        wet,
    }
}

fn sum(colours: &Colours) -> f32 {
    colours.iter().flatten().sum()
}

#[test]
fn a_mark_far_wider_than_the_toy_wets_all_of_it_in_a_film_and_live() {
    let seen = Seen::new();
    for shown in [Seen::film, Seen::live] {
        let dry = sum(&shown(&seen, Vec::new()).1);
        assert!(dry > 0.0, "nothing is shown");
        let wet = |far: f32, radius: f32| {
            let own = shown(&seen, vec![mark(Vec3::X, far, radius, 0.0, 1.0)]);
            sum(&own.1) / dry
        };
        let soaked = wet(0.0, 1e6);
        assert!(soaked < 0.8, "{soaked}");
        for size in [1e8, 1e15, 1e17, 1e18, 1e19, 1e20, 1e30, 1e38] {
            for side in [1.0, -1.0] {
                let whole = wet(size * side, size * 3.0);
                assert!((whole - soaked).abs() < 1e-3, "{size}: {whole}");
                let half = wet(size * side * 0.75, size);
                let want = f32::midpoint(1.0, soaked);
                assert!((half - want).abs() < 1e-3, "{size}: half is {half}");
                let none = wet(size * side * 1.5, size);
                assert!((none - 1.0).abs() < 1e-6, "{size}: none is {none}");
            }
        }
    }
}

#[test]
fn a_far_and_wide_mark_presses_every_fibre_the_same_way_at_every_size() {
    let seen = Seen::new();
    let way = Vec3::new(0.2, -0.1, 0.25);
    for shown in [Seen::film, Seen::live] {
        let pressed = |size: f32| shown(&seen, vec![mark(way, size, size, 0.9, 0.2)]).0;
        let still = shown(&seen, Vec::new()).0;
        let near = pressed(1e8);
        let place = |&[x, y, z, _]: &[f32; 4]| Vec3::new(x, y, z);
        let most = |one: &[[f32; 4]], other: &[[f32; 4]]| {
            assert_eq!(one.len(), other.len());
            let both = one.iter().zip(other);
            let far = both.map(|(one, other)| place(one).distance(place(other)));
            far.fold(0.0, f32::max)
        };
        assert!(most(&near, &still) > 0.01, "nothing is pressed");
        for size in [1e14, 1e16, 1e19, 1e20, 1e30, 3e38] {
            let off = most(&pressed(size), &near);
            assert!(off < 1e-4, "{size}: {off} off");
        }
    }
}

#[test]
fn whatever_finite_way_a_place_went_the_record_can_be_written_and_read() {
    let toy = Seen::new().toy;
    let palette = toy.palette(&idle(), &plain());
    for far in [0.01, 1e10, 1e33, 1e34, 1e38, f32::MAX] {
        for side in [1.0, -1.0] {
            let recorder = toy.recorder("far", SECONDS, 0.2 * toy.height());
            let mut recorder = recorder.unwrap_or_else(|e| unreachable!("{e}"));
            let to = Vec3::splat(far * side);
            for free in [Vec3::ZERO, -to] {
                let went = vec![[free, to]; recorder.places().count()];
                recorder.frame(&palette, SoftLate::default(), &went);
            }
            let own = recorder.done();
            let read = own.to_json();
            let read = read.and_then(|json| SoftMotion::from_json_str(&json));
            assert!(read.is_ok_and(|read| read == own), "{to}");
            let all = own.frames.iter().flat_map(|frame| &frame.moved);
            let long = |own: &SoftPlace| (Vec3::from(own.by) / far).length();
            assert!(all.clone().count() > 100);
            assert!(all.map(long).all(|long| long > 0.9), "{to} is lost");
        }
    }
}

#[test]
fn a_mark_out_of_its_range_does_not_spoil_the_record() {
    let toy = Seen::new().toy;
    let recorder = toy.recorder("marked", SECONDS, 0.2 * toy.height());
    let mut recorder = recorder.unwrap_or_else(|e| unreachable!("{e}"));
    for (pressed, wet) in [(3.0, -1.0), (f32::NAN, 0.5), (0.5, f32::MAX)] {
        recorder
            .marks
            .press(mark(Vec3::X, pressed.max(0.0), 0.1, pressed, wet));
        recorder
            .marks
            .press(mark(Vec3::X, f32::NAN, 0.1, pressed, wet));
    }
    let palette = vec![Mat4::IDENTITY; 1];
    recorder.frame(&palette, SoftLate::default(), &[]);
    let own = recorder.done();
    let read = own.to_json();
    let read = read.and_then(|json| SoftMotion::from_json_str(&json));
    let marks = own.frames.first().map_or(0, |frame| frame.marks.len());
    assert!(marks > 1 && read.is_ok_and(|read| read == own));
}
