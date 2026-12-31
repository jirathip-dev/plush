use crate::BodyShape;
use crate::gesture::ease;
use crate::ground::Posture;
use crate::leg::{Ankle, rest, sole};

const TUCK: f32 = 90.0;
const HIGHEST: f32 = 0.5;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Place {
    Back(f32),
    Ahead(f32, f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Pace {
    Even,
    Falls,
    Rises,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Key {
    pub(crate) at: f32,
    pub(crate) pace: Pace,
    pub(crate) sink: f32,
    pub(crate) body: [f32; 2],
    pub(crate) head: [f32; 3],
    pub(crate) arms: [[f32; 2]; 2],
    pub(crate) elbows: [f32; 2],
    pub(crate) tuck: f32,
    pub(crate) feet: [Place; 2],
}

const STAND: [Place; 2] = [Place::Back(0.0), Place::Back(0.0)];

pub(crate) const DOWN: Key = Key {
    at: 1.0,
    pace: Pace::Even,
    sink: 1.0,
    body: [-86.0, 0.0],
    head: [-4.0, 14.0, 5.0],
    arms: [[4.0, 62.0], [-6.0, 54.0]],
    elbows: [18.0, 26.0],
    tuck: 1.0,
    feet: [
        Place::Ahead(0.06, 0.62, 0.0),
        Place::Ahead(0.10, 0.74, 12.0),
    ],
};

const UP: Key = Key {
    tuck: 0.0,
    feet: STAND,
    ..DOWN
};

pub(crate) const DODGE: [Key; 2] = [
    Key {
        at: 0.30,
        sink: 0.46,
        body: [16.0, -28.0],
        head: [-8.0, 0.0, 12.0],
        arms: [[-46.0, 40.0], [-58.0, 24.0]],
        elbows: [24.0, 38.0],
        ..UP
    },
    Key {
        at: 0.56,
        sink: 0.38,
        body: [12.0, -24.0],
        head: [-5.0, 0.0, 10.0],
        arms: [[-44.0, 36.0], [-54.0, 24.0]],
        elbows: [22.0, 34.0],
        ..UP
    },
];

pub(crate) const STAGGER: [Key; 3] = [
    Key {
        at: 0.20,
        sink: 0.06,
        body: [-18.0, 6.0],
        head: [12.0, -8.0, 4.0],
        arms: [[-30.0, 40.0], [-40.0, 46.0]],
        elbows: [16.0, 20.0],
        ..UP
    },
    Key {
        at: 0.42,
        sink: 0.18,
        body: [-12.0, -5.0],
        head: [8.0, 6.0, -4.0],
        arms: [[-24.0, 52.0], [-30.0, 36.0]],
        elbows: [20.0, 16.0],
        feet: [Place::Back(0.0), Place::Back(0.50)],
        ..UP
    },
    Key {
        at: 0.66,
        sink: 0.14,
        body: [12.0, 3.0],
        head: [6.0, 2.0, 0.0],
        arms: [[-34.0, 30.0], [-34.0, 28.0]],
        elbows: [20.0, 20.0],
        feet: [Place::Back(0.0), Place::Back(0.50)],
        ..UP
    },
];

pub(crate) const KNOCKDOWN: [Key; 4] = [
    Key {
        at: 0.20,
        sink: 0.12,
        body: [-20.0, 4.0],
        head: [14.0, 0.0, 0.0],
        arms: [[-34.0, 52.0], [-44.0, 58.0]],
        elbows: [14.0, 18.0],
        tuck: 0.3,
        ..UP
    },
    Key {
        at: 0.56,
        pace: Pace::Falls,
        head: [10.0, 0.0, 0.0],
        ..DOWN
    },
    Key {
        at: 0.70,
        body: [-79.0, 0.0],
        head: [2.0, 6.0, 2.0],
        arms: [[-16.0, 58.0], [-22.0, 52.0]],
        ..DOWN
    },
    DOWN,
];

pub(crate) const GET_UP: [Key; 2] = [
    Key {
        at: 0.40,
        sink: 1.0,
        body: [4.0, 5.0],
        head: [10.0, 0.0, -4.0],
        arms: [[14.0, 34.0], [-8.0, 34.0]],
        elbows: [6.0, 24.0],
        feet: [Place::Ahead(0.0, 0.62, 0.0), Place::Ahead(0.0, 0.74, 0.0)],
        ..UP
    },
    Key {
        at: 0.70,
        pace: Pace::Rises,
        sink: 0.50,
        body: [24.0, 0.0],
        head: [-10.0, 0.0, 0.0],
        arms: [[-44.0, 18.0], [-44.0, 18.0]],
        elbows: [30.0, 30.0],
        ..UP
    },
];

pub(crate) const DEFEAT: [Key; 3] = [
    Key {
        at: 0.28,
        sink: 0.34,
        body: [-6.0, 4.0],
        head: [16.0, 0.0, 6.0],
        arms: [[-22.0, 24.0], [-26.0, 22.0]],
        elbows: [14.0, 16.0],
        ..UP
    },
    Key {
        at: 0.60,
        pace: Pace::Falls,
        body: [2.0, 2.0],
        head: [12.0, 0.0, 6.0],
        arms: [[-24.0, 32.0], [-26.0, 30.0]],
        elbows: [16.0, 18.0],
        feet: [
            Place::Ahead(0.10, 0.86, 40.0),
            Place::Ahead(0.10, 0.86, 40.0),
        ],
        ..UP
    },
    Key {
        body: [20.0, 4.0],
        head: [30.0, 0.0, 10.0],
        arms: [[-34.0, 22.0], [-36.0, 20.0]],
        elbows: [12.0, 14.0],
        feet: [
            Place::Ahead(0.10, 0.86, 48.0),
            Place::Ahead(0.10, 0.86, 40.0),
        ],
        ..UP
    },
];

impl Pace {
    pub(crate) fn shares(self, t: f32) -> [f32; 2] {
        let (even, left) = (ease(t), 1.0 - ease(t));
        match self {
            Self::Even => [even, even],
            Self::Falls => [t * t, 1.0 - left * left.sqrt()],
            Self::Rises => [1.0 - left * left * left, even * even],
        }
    }
}

impl Key {
    pub(crate) fn posture(&self, shape: &BodyShape, stand: &Posture) -> Posture {
        let mut to = stand.clone();
        let pose = &mut to.pose;
        [pose.lean, pose.roll] = self.body;
        pose.head = self.head;
        let [[left, left_out], [right, right_out]] = self.arms;
        (pose.arm_l, pose.arm_r) = ([left, -left_out], [right, right_out]);
        [pose.elbow_l, pose.elbow_r] = self.elbows;
        pose.tail += (TUCK - pose.tail) * self.tuck;
        to.sink = self.sink;
        let ([l, r], [left, right]) = (stand.ankles, self.feet);
        let clear = |own: Ankle| own.at.y - sole(shape.foot, own.pitch);
        let stands = rest(shape).y - sole(shape.foot, 0.0);
        let level = clear(l)
            .min(clear(r))
            .min(HIGHEST * shape.leg_length())
            .max(stands);
        let set = |own, place, side| placed(shape, level, own, place, side);
        to.ankles = [set(l, left, -1.0), set(r, right, 1.0)];
        to
    }
}

fn placed(shape: &BodyShape, level: f32, stand: Ankle, place: Place, side: f32) -> Ankle {
    let rig = &shape.rig;
    let length = shape.leg_length();
    let mut ankle = stand;
    match place {
        Place::Back(by) => {
            ankle.at.z -= by * length;
            if by > 0.0 {
                ankle.at.y = ankle.at.y.min(level + sole(shape.foot, ankle.pitch));
            }
        }
        Place::Ahead(out, ahead, toes) => {
            ankle.pitch = -toes;
            ankle.at.x = side * (rig.hip_joint[0] + out * length);
            ankle.at.y = sole(shape.foot, ankle.pitch);
            ankle.at.z = rig.hip_joint[2] + ahead * length;
        }
    }
    ankle
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_family = "wasm"))]
    mod property_keys;
}
