use std::collections::{BTreeMap, BTreeSet};

use loom_render::{Mat4, Skin, Vec3};
use plushspec::{PlushSpecError, SoftFrame, SoftLate, SoftMotion, SoftPlace};

use super::dent::bent;
use super::stiff::Stiff;
use super::{Marks, Sewn};
use crate::form::weigh::Weigher;

const STILL: f32 = 0.0003;
const FINE: f64 = 1e5;

/// Writes a simulation down as a [`SoftMotion`], frame by frame.
#[derive(Clone, Debug)]
pub struct Recorder {
    /// Where the fibres are pressed or wet. A host presses what its simulation did, after each of its steps: `loom-physics` tells of the last step alone, and a short touch may end before the frame does. Every frame lets its time go by.
    pub marks: Marks,
    places: Vec<([i32; 3], Vec3, Skin)>,
    still: f32,
    motion: SoftMotion,
}

fn placed(palette: &[Mat4], skin: &Skin) -> Mat4 {
    bent(skin, |joint| {
        let own = palette.get(usize::from(joint));
        own.copied().unwrap_or(Mat4::IDENTITY)
    })
}

impl Sewn {
    /// Starts to write down what is done to this toy, `seconds` a frame, where a dent is told every `grain` metres. Both are over 0, and a `grain` too fine for a file to tell of the whole toy is refused.
    pub fn recorder(
        &self,
        id: impl Into<String>,
        seconds: f32,
        grain: f32,
    ) -> Result<Recorder, PlushSpecError> {
        let motion = SoftMotion::new(id, seconds, grain)?;
        let field = &self.doll.field;
        let weigher = Weigher::new(field, &self.doll.pattern);
        let meshes = [true, false].map(|near| self.meshes(near));
        let seats = meshes.map(|meshes| Stiff::all(meshes, field));
        let seats = seats.iter().flatten().flat_map(|part| &part.seat).copied();
        let soft = meshes.into_iter().flatten().flat_map(|mesh| {
            let own = mesh.vertices.iter().zip(&mesh.parts);
            own.filter(|(_, part)| **part == 0)
                .map(|(vertex, _)| Vec3::from(vertex.at))
        });
        let mut places = BTreeMap::new();
        for at in soft.chain(seats) {
            for on in around(at, grain)? {
                places.entry(on).or_insert_with(|| {
                    let at = Vec3::from(SoftPlace::rest(on, grain));
                    (at, weigher.skin(at))
                });
            }
        }
        let own = places.into_iter().map(|(on, (at, skin))| (on, at, skin));
        Ok(Recorder {
            marks: Marks::default(),
            places: own.collect(),
            still: STILL * field.unit,
            motion,
        })
    }

    /// Where the place `at` of the toy at rest, in its body or on it, is when `palette` bends it: what leads a soft body along a pose.
    #[must_use]
    pub fn carried(&self, palette: &[Mat4], at: Vec3) -> Vec3 {
        let weigher = Weigher::new(&self.doll.field, &self.doll.pattern);
        placed(palette, &weigher.skin(at)).transform_point3(at)
    }

    /// Which place of the toy at rest is at `at` when `palette` bends it, by the skin nearest there: where a mark goes for what touches the toy.
    #[must_use]
    pub fn rests(&self, palette: &[Mat4], at: Vec3) -> Vec3 {
        let mut best = (f32::INFINITY, Mat4::IDENTITY);
        for mesh in self.meshes(false) {
            for (vertex, skin) in mesh.vertices.iter().zip(&mesh.skins) {
                let own = placed(palette, skin);
                let off = own.transform_point3(vertex.at.into()).distance_squared(at);
                if off < best.0 {
                    best = (off, own);
                }
            }
        }
        best.1.inverse().transform_point3(at)
    }
}

fn steps(x: f32, grain: f32) -> Option<BTreeSet<i32>> {
    let half = grain * 0.5;
    let all = [x - half, x, x + half].into_iter();
    let all = all.flat_map(|x| SoftPlace::beside(x, grain));
    all.map(|step| Some(step?.0)).collect()
}

fn around(at: Vec3, grain: f32) -> Result<Vec<[i32; 3]>, PlushSpecError> {
    let [Some(x), Some(y), Some(z)] = at.to_array().map(|x| steps(x, grain)) else {
        let at = format!("a grain of {grain} is too fine to tell of {at}");
        return Err(PlushSpecError::MotionNotSound { at });
    };
    let sheet = x.iter().flat_map(|x| y.iter().map(move |y| (*x, *y)));
    let all = sheet.flat_map(|(x, y)| z.iter().map(move |z| [x, y, *z]));
    Ok(all.collect())
}

fn told(bend: Mat4, [free, now]: [Vec3; 2], still: f32) -> Option<Vec3> {
    let went = now.as_dvec3() - free.as_dvec3();
    let by = bend.as_dmat4().transform_vector3(went);
    let left = 1.0 - f64::from(still) / by.length();
    let by = (by * left * FINE).round() / FINE;
    let by = by.clamp(Vec3::MIN.as_dvec3(), Vec3::MAX.as_dvec3());
    (left > 0.0).then(|| by.as_vec3())
}

impl Recorder {
    /// The places of the toy at rest that the motion can tell of, for the host to bind to its soft bodies once.
    pub fn places(&self) -> impl Iterator<Item = Vec3> {
        self.places.iter().map(|(_, at, _)| *at)
    }

    /// Adds a frame of the toy that `palette` bends. `went` has, for each of [`Recorder::places`], where it is in the toy's own space with nothing pressing it, and where it is now. Take the first from a second soft body that is led the same way and meets nothing: what only the coarseness of the bodies makes is then in both, and a frame with no pressure comes out empty.
    pub fn frame(&mut self, palette: &[Mat4], late: SoftLate, went: &[[Vec3; 2]]) {
        let all = self.places.iter().zip(went);
        let moved = all.filter_map(|((on, _, skin), [free, now])| {
            let bend = placed(palette, skin).inverse();
            let by = told(bend, [*free, *now], self.still)?.to_array();
            Some(SoftPlace { on: *on, by })
        });
        let frame = SoftFrame {
            moved: moved.collect(),
            late,
            marks: self.marks.now(),
        };
        self.motion.frames.push(frame);
        self.marks.pass(self.motion.seconds);
    }

    /// The motion so far.
    #[must_use]
    pub fn motion(&self) -> &SoftMotion {
        &self.motion
    }

    #[must_use]
    pub fn done(self) -> SoftMotion {
        self.motion
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plushspec::SoftField;

    const FAR: [f32; 6] = [0.05, 0.3, 0.327_67, 0.327_68, 0.327_69, 1.7];

    fn ways(grain: f32) -> [Vec3; 7] {
        let half = grain * 0.5;
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|way| way * half);
        [Vec3::ZERO, x, y, z, -x, -y, -z]
    }

    #[test]
    fn a_motion_is_found_again_where_it_was_written_down_however_fine_the_grain() {
        let by = [0.01, -0.02, 0.03];
        for grain in [0.035, 1e-3, 1e-5, 1e-6, 1e-9] {
            for (far, side) in FAR.iter().flat_map(|far| [(far, 1.0), (far, -1.0)]) {
                for way in [Vec3::X, Vec3::Y, Vec3::Z] {
                    let at = way * *far * side + Vec3::splat(0.011);
                    let on = around(at, grain).unwrap_or_default();
                    let off = |on: &[i32; 3]| Vec3::from(SoftPlace::rest(*on, grain)) - at;
                    let most = 2.0 * grain + 1e-6;
                    assert!(on.iter().all(|on| off(on).abs().max_element() <= most));
                    let moved: Vec<_> = on.iter().map(|on| SoftPlace { on: *on, by }).collect();
                    let field = SoftField::new(grain, &moved);
                    for way in ways(grain) {
                        let own = Vec3::from(field.at((at + way).to_array()));
                        let off = own.distance(by.into());
                        assert!(off < 1e-6, "{at} by {grain}: {own}");
                    }
                }
            }
        }
    }

    #[test]
    fn any_finite_way_is_told_in_finite_numbers() {
        let turn = Mat4::from_rotation_z(0.5) * Mat4::from_translation(Vec3::splat(0.7));
        for bend in [Mat4::IDENTITY, turn] {
            for far in [1e-3, 1.0, 1e10, 1e33, 1e34, 1e38] {
                for way in [Vec3::ONE, Vec3::NEG_ONE, Vec3::X] {
                    let went = way * far;
                    let by = told(bend, [Vec3::ZERO, went], 1e-6).unwrap_or(Vec3::NAN);
                    let rest = bend.transform_vector3(went);
                    let off = (by / far).distance(rest / far);
                    assert!(off * far < 2e-5 || off < 1e-6, "{rest} is told as {by}");
                }
            }
            let ends = [Vec3::MIN, Vec3::MAX];
            assert!(told(bend, ends, 1e-6).is_some_and(Vec3::is_finite));
        }
        let ends = told(Mat4::IDENTITY, [Vec3::MIN, Vec3::MAX], 1e-6);
        assert_eq!(ends, Some(Vec3::MAX));
        let ends = told(Mat4::IDENTITY, [Vec3::MAX, Vec3::MIN], 1e-6);
        assert_eq!(ends, Some(Vec3::MIN));
    }

    #[test]
    fn what_counts_as_still_is_not_told_and_the_rest_is_told_in_even_steps() {
        let by = |x: f32| told(Mat4::IDENTITY, [Vec3::X, Vec3::X * (1.0 + x)], 0.25);
        assert_eq!(by(0.0), None);
        assert_eq!(by(0.25), None);
        assert_eq!(by(-0.5), Some(Vec3::X * -0.25));
        assert_eq!(by(f32::NAN), None);
        let fine = Vec3::Y * 0.123_456_7;
        let own = told(Mat4::IDENTITY, [Vec3::ZERO, fine], 0.0);
        assert_eq!(own, Some(Vec3::Y * 0.123_46));
    }

    #[test]
    fn a_place_that_no_file_can_tell_is_refused_on_both_sides() {
        for at in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::NEG_Z] {
            assert!(around(at, 4.66e-10).is_ok(), "{at}");
            for grain in [4.65e-10, 1e-12, 1e-40] {
                let told = around(at, grain).map_err(|e| e.to_string());
                assert!(told.is_err_and(|e| e.contains("too fine")), "{at} {grain}");
            }
        }
    }
}
