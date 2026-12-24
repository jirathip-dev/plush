#[derive(Clone, Copy)]
pub(crate) enum Place {
    Back(f32),
    Ahead(f32, f32, f32),
}

#[derive(Clone, Copy)]
pub(crate) struct Key {
    pub(crate) at: f32,
    pub(crate) falls: bool,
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
    falls: false,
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

pub(crate) const DODGE: [Key; 2] = [
    Key {
        at: 0.30,
        sink: 0.46,
        body: [16.0, -28.0],
        head: [-8.0, 0.0, 12.0],
        arms: [[-46.0, 40.0], [-58.0, 24.0]],
        elbows: [24.0, 38.0],
        tuck: 0.0,
        feet: STAND,
        ..DOWN
    },
    Key {
        at: 0.56,
        sink: 0.38,
        body: [12.0, -24.0],
        head: [-5.0, 0.0, 10.0],
        arms: [[-44.0, 36.0], [-54.0, 24.0]],
        elbows: [22.0, 34.0],
        tuck: 0.0,
        feet: STAND,
        ..DOWN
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
        tuck: 0.0,
        feet: STAND,
        ..DOWN
    },
    Key {
        at: 0.42,
        sink: 0.18,
        body: [-12.0, -5.0],
        head: [8.0, 6.0, -4.0],
        arms: [[-24.0, 52.0], [-30.0, 36.0]],
        elbows: [20.0, 16.0],
        tuck: 0.0,
        feet: [Place::Back(0.0), Place::Back(0.50)],
        ..DOWN
    },
    Key {
        at: 0.66,
        sink: 0.14,
        body: [12.0, 3.0],
        head: [6.0, 2.0, 0.0],
        arms: [[-34.0, 30.0], [-34.0, 28.0]],
        elbows: [20.0, 20.0],
        tuck: 0.0,
        feet: [Place::Back(0.0), Place::Back(0.50)],
        ..DOWN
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
        feet: STAND,
        ..DOWN
    },
    Key {
        at: 0.56,
        falls: true,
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
        tuck: 0.0,
        feet: [Place::Ahead(0.0, 0.62, 0.0), Place::Ahead(0.0, 0.74, 0.0)],
        ..DOWN
    },
    Key {
        at: 0.70,
        sink: 0.50,
        body: [24.0, 0.0],
        head: [-10.0, 0.0, 0.0],
        arms: [[-44.0, 18.0], [-44.0, 18.0]],
        elbows: [30.0, 30.0],
        tuck: 0.0,
        feet: STAND,
        ..DOWN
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
        tuck: 0.0,
        feet: STAND,
        ..DOWN
    },
    Key {
        at: 0.60,
        falls: true,
        body: [2.0, 2.0],
        head: [12.0, 0.0, 6.0],
        arms: [[-24.0, 32.0], [-26.0, 30.0]],
        elbows: [16.0, 18.0],
        tuck: 0.0,
        feet: [
            Place::Ahead(0.10, 0.86, 40.0),
            Place::Ahead(0.10, 0.86, 40.0),
        ],
        ..DOWN
    },
    Key {
        body: [20.0, 4.0],
        head: [30.0, 0.0, 10.0],
        arms: [[-34.0, 22.0], [-36.0, 20.0]],
        elbows: [12.0, 14.0],
        tuck: 0.0,
        feet: [
            Place::Ahead(0.10, 0.86, 48.0),
            Place::Ahead(0.10, 0.86, 40.0),
        ],
        ..DOWN
    },
];
