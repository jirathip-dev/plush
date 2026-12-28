use loom_render::{Instance, Mat4, Vec3};
use plush_loom::{Expression, Face, Gaze, Look, Sides, Talk, portrait_pose};
use plush_sewn::pattern::Reach;
use plush_sewn::{Outfit, Pattern};
use plushspec::PlushRigPose;

use super::stage::Failed;
use super::{Shop, Shown};

struct Act {
    pose: PlushRigPose,
    face: Face,
    seen: Option<Vec3>,
    follow: f32,
}

fn act(pose: PlushRigPose, face: Face) -> Act {
    Act {
        pose,
        face,
        seen: None,
        follow: 0.0,
    }
}

fn still() -> PlushRigPose {
    PlushRigPose {
        view: 0.0,
        ..portrait_pose(Expression::Neutral)
    }
}

type Row = (&'static str, [Act; 3]);

fn set(face: Face) -> Act {
    act(still(), face)
}

fn left(left: f32) -> Sides {
    Sides { left, right: 0.0 }
}

fn right(right: f32) -> Sides {
    Sides { left: 0.0, right }
}

fn rows() -> [Row; 5] {
    let mood = |kind: Expression| act(portrait_pose(kind), kind.face());
    let known = [Expression::Neutral, Expression::Happy, Expression::Focused];
    let moods = [Expression::Sad, Expression::Angry, Expression::Surprised];
    let seen = |x: f32, y: f32, follow: f32| Act {
        seen: Some(Vec3::new(x, y, 1.6)),
        follow,
        ..set(Face::default())
    };
    let looks = [
        seen(-2.5, 0.0, 0.0),
        seen(2.5, 1.4, 0.0),
        seen(-2.5, 0.0, 0.8),
    ];
    [
        ("set", known.map(mood)),
        ("moods", moods.map(mood)),
        ("looks", looks),
        ("sides", sides()),
        ("ends", ends()),
    ]
}

fn sides() -> [Act; 3] {
    let rest = Face::default();
    [
        set(Face {
            blink: right(1.0),
            smile: right(1.0),
            ..rest
        }),
        set(Face {
            raise: left(1.0),
            knit: right(0.5),
            smile: left(-0.6),
            ..rest
        }),
        set(Face {
            blink: Sides::both(0.5),
            ..rest
        }),
    ]
}

fn ends() -> [Act; 3] {
    let rest = Face::default();
    [
        set(Face {
            smile: Sides::both(-1.0),
            raise: Sides::both(1.0),
            knit: Sides::both(-1.0),
            ..rest
        }),
        set(Face {
            smile: Sides::both(1.0),
            raise: Sides::both(1.0),
            squint: Sides::both(1.0),
            ..rest
        }),
        set(Talk::Plead.face(rest, 0.33)),
    ]
}

impl Shop {
    pub(crate) fn acts(&mut self, word: &str, pattern: &Pattern) -> Result<(), Failed> {
        let shown = self.sew(word, pattern, &Outfit::default());
        for (name, acts) in rows() {
            self.shown_acts(&format!("{word}-{name}"), &shown, pattern, &acts)?;
        }
        self.close(&format!("{word}-close"), &shown, pattern)?;
        let mut shy = pattern.clone();
        shy.face.reach = Reach::of(0.45);
        let shown = self.sew(word, &shy, &Outfit::default());
        for (name, acts) in rows().into_iter().take(3) {
            self.shown_acts(&format!("{word}-shy-{name}"), &shown, &shy, &acts)?;
        }
        Ok(())
    }

    fn close(&mut self, name: &str, shown: &Shown, pattern: &Pattern) -> Result<(), Failed> {
        let brow = pattern.face.eye.size * 0.5;
        let middle = Vec3::Y * (shown.sewn.eye_height() - brow);
        let place = Mat4::from_rotation_y(0.35);
        let gaze = Gaze::at(middle + Vec3::new(-2.0, 0.4, 2.0), &place);
        for (kind, face) in [
            ("sad", Expression::Sad.face().looking(gaze)),
            ("surprised", Expression::Surprised.face()),
            ("rest", Face::default()),
        ] {
            let from = middle + Vec3::new(0.1, 0.05, 2.0) * shown.wide.max(0.3) * 1.6;
            let mut scene = self.stage.scene(from, middle, 0.36);
            let look = Look {
                face,
                ..Look::default()
            };
            let mut pose = still();
            pose.head = [0.0; 3];
            let palette = shown.sewn.palette(&pose, &look);
            for figure in shown
                .toy
                .figures(&palette, Instance::new(place, [1.0; 4]), true)
            {
                scene.figure(figure);
            }
            let path = self.out.join(format!("{name}-{kind}.bmp"));
            self.stage.shoot(&scene, &path)?;
        }
        Ok(())
    }

    fn shown_acts(
        &mut self,
        name: &str,
        shown: &Shown,
        pattern: &Pattern,
        acts: &[Act; 3],
    ) -> Result<(), Failed> {
        let tall = shown.sewn.height();
        let wide = shown.wide / tall;
        let middle = Vec3::Y * shown.sewn.eye_height();
        let mut scene = self.stage.scene(
            middle + Vec3::new(0.0, 0.05, 2.75) * tall,
            middle - Vec3::Y * 0.04 * tall,
            0.82 * wide.max(0.25),
        );
        for (x, act) in [-0.58_f32, 0.0, 0.58].into_iter().zip(acts) {
            let place = Mat4::from_translation(Vec3::X * x * 2.1 * wide * tall)
                * Mat4::from_rotation_y(0.10 - x * 0.35);
            let seen = act.seen.map(|seen| {
                let ahead = place.transform_vector3(seen * tall);
                Gaze::at(place.w_axis.truncate() + middle + ahead, &place)
            });
            let gaze = seen.unwrap_or_default();
            let mut pose = act.pose.clone();
            pose.view = 0.0;
            let pose = gaze.followed(&pattern.rig, &pose, act.follow);
            let look = Look {
                face: act.face.looking(gaze),
                ..Look::default()
            };
            println!("{name}: cannot show {:?}", shown.sewn.unshown(&look.face));
            let palette = shown.sewn.palette(&pose, &look);
            for figure in shown
                .toy
                .figures(&palette, Instance::new(place, [1.0; 4]), true)
            {
                scene.figure(figure);
            }
        }
        self.stage
            .shoot(&scene, &self.out.join(format!("{name}.bmp")))
    }
}
