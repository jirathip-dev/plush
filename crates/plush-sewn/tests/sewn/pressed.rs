use loom_physics::{Bound, Kind, Part, Piece, PieceId, Quat, Shape, Soft, SoftId, World};
use loom_render::{Mat4, Vec3};
use plush_loom::Look;
use plush_sewn::{Place, Sewn};
use plushspec::{PlushRigPose, SoftLate, SoftMark, SoftMotion};

pub const SECONDS: f32 = 1.0 / 24.0;
pub const STEPS: u8 = 4;

/// A hard ball that is put to a soft toy at a named place. Its sizes are shares of the toy's height.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub place: Place,
    pub ball: f32,
    pub deep: f32,
}

struct Flesh {
    middle: Vec3,
    radius: f32,
}

fn flesh(toy: &Sewn, at: Vec3, out: Vec3) -> Flesh {
    let tall = toy.height();
    let places = toy.meshes(true).iter().flat_map(|mesh| &mesh.vertices);
    let deep = places.filter_map(|vertex| {
        let off = at - Vec3::from(vertex.at);
        let along = off.dot(out);
        let beside = (off - out * along).length();
        (beside < 0.05 * tall).then_some(along)
    });
    let radius = (deep.fold(0.0, f32::max) * 0.5).clamp(0.04 * tall, 0.20 * tall);
    Flesh {
        middle: at - out * radius,
        radius,
    }
}

fn soft(world: &mut World, Flesh { middle, radius }: &Flesh) -> SoftId {
    let part = Part {
        at: *middle,
        density: 60.0,
        ..Part::from(Shape::Ball { radius: *radius })
    };
    world.add_soft(Soft::stuffed([part], radius * 0.28))
}

/// Where a named place is on the toy at rest, and the way out there.
pub fn named(toy: &Sewn, place: Place) -> (Vec3, Vec3) {
    let surface = toy.surface(true);
    let posed = surface.touchable().pose(Mat4::IDENTITY, &[]);
    let spot = surface.named(place).zip(posed);
    let spot = spot.and_then(|(spot, posed)| posed.at(spot));
    let at = surface.at_rest(place);
    at.zip(spot)
        .map_or_else(|| unreachable!("{place:?}"), |(at, spot)| (at, spot.faces))
}

struct Aim<'a> {
    toy: &'a Sewn,
    press: Press,
    rest: Vec3,
    out: Vec3,
}

impl Aim<'_> {
    fn ball(&self) -> f32 {
        self.press.ball * self.toy.height()
    }

    fn there(&self, palette: &[Mat4], deep: f32) -> Vec3 {
        let tall = self.toy.height();
        let [at, from] = [0.0, 0.1].map(|off| {
            let at = self.rest + self.out * off * tall;
            self.toy.carried(palette, at)
        });
        at + (from - at).normalize() * (self.ball() - deep * self.press.deep * tall)
    }
}

struct Worlds {
    flesh: Flesh,
    both: [World; 2],
    bodies: [SoftId; 2],
    ball: PieceId,
    bound: Vec<Option<Bound>>,
}

impl Worlds {
    fn new(aim: &Aim, start: Vec3, places: &[Vec3]) -> Self {
        let flesh = flesh(aim.toy, aim.rest, aim.out);
        let mut both = [World::default(), World::default()];
        let bodies = both.each_mut().map(|world| {
            world.gravity = Vec3::ZERO;
            soft(world, &flesh)
        });
        let heavy = Part {
            density: 4000.0,
            ..Part::from(Shape::Ball { radius: aim.ball() })
        };
        let [calm, touched] = &mut both;
        let ball = touched.add(Piece::new(Kind::Free, [heavy]).placed(start, Quat::IDENTITY));
        let own = bodies.first().and_then(|body| calm.soft(*body));
        let near = |at: &Vec3| at.distance(flesh.middle) < flesh.radius * 1.2;
        let bind = |at: &Vec3| own.filter(|_| near(at)).map(|own| own.bind(*at));
        let bound = places.iter().map(bind).collect();
        Self {
            flesh,
            both,
            bodies,
            ball,
            bound,
        }
    }

    fn step(&mut self, toy: &Sewn, palette: &[Mat4], to: Vec3, dt: f32) {
        for (world, body) in self.both.iter_mut().zip(self.bodies) {
            world.lead(body, &|own| toy.carried(palette, own), self.flesh.radius);
            if let Some(ball) = world.piece_mut(self.ball) {
                ball.velocity = (to - ball.place().0) / dt;
            }
            world.step(dt, &|_| -100.0);
        }
    }

    fn went(&self) -> Vec<[Vec3; 2]> {
        let ([free, touched], [calm, moved]) = (&self.both, self.bodies);
        let both = free.soft(calm).zip(touched.soft(moved));
        let went = self.bound.iter().map(|bound| {
            let both = both.zip(bound.as_ref());
            both.map_or([Vec3::ZERO; 2], |((calm, moved), bound)| {
                [calm.at(bound), moved.at(bound)]
            })
        });
        went.collect()
    }

    fn marks(&self, aim: &Aim, palette: &[Mat4]) -> Vec<SoftMark> {
        let [_, touched] = &self.both;
        let marks = touched.presses().iter().map(|own| SoftMark {
            at: aim.toy.rests(palette, own.at).to_array(),
            radius: aim.ball() * 1.2,
            pressed: (own.depth / (0.02 * aim.toy.height())).clamp(0.0, 1.0),
            wet: 0.0,
        });
        marks.collect()
    }
}

/// Presses the toy for `frames` frames with loom's soft bodies and writes it down, while it acts as `pose` tells by the seconds gone. `way` tells how deep the ball is, from 1 for all of it to under 0 for off the skin.
pub fn film(
    toy: &Sewn,
    pose: impl Fn(f32) -> PlushRigPose,
    press: Press,
    frames: u16,
    way: impl Fn(f32) -> f32,
) -> SoftMotion {
    let look = Look::default();
    let (rest, out) = named(toy, press.place);
    let aim = Aim {
        toy,
        press,
        rest,
        out,
    };
    let recorder = toy.recorder("pressed", SECONDS, 0.035 * toy.height());
    let mut recorder = recorder.unwrap_or_else(|e| unreachable!("{e}"));
    let places: Vec<Vec3> = recorder.places().collect();
    let mut palette = toy.palette(&pose(0.0), &look);
    let mut worlds = Worlds::new(&aim, aim.there(&palette, way(0.0)), &places);
    let dt = SECONDS / f32::from(STEPS);
    let mut steps = 0.0;
    for _ in 0..frames {
        for _ in 0..STEPS {
            steps += 1.0;
            palette = toy.palette(&pose(steps * dt), &look);
            worlds.step(toy, &palette, aim.there(&palette, way(steps * dt)), dt);
            for mark in worlds.marks(&aim, &palette) {
                recorder.marks.press(mark);
            }
        }
        recorder.frame(&palette, SoftLate::default(), &worlds.went());
    }
    recorder.done()
}
