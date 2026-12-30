use super::connect::{Family, Neighbour, Pipe};
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

pub const SOURCE: u8 = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WireColor {
    Red,
    Blue,
    Green,
    Yellow,
}

impl WireColor {
    pub const ALL: [WireColor; 4] = [
        WireColor::Red,
        WireColor::Blue,
        WireColor::Green,
        WireColor::Yellow,
    ];

    const fn edge(self) -> [f32; 3] {
        match self {
            WireColor::Red => [0.25, 0.75, 0.25],
            WireColor::Blue => [0.75, 0.75, 0.75],
            WireColor::Green => [0.75, 0.25, 0.25],
            WireColor::Yellow => [0.25, 0.25, 0.75],
        }
    }

    pub fn boxes(self, links: u8) -> Vec<[f32; 6]> {
        let edge = self.edge();
        let on = |side: Direction| links & side.bit() != 0;
        let ends = [
            (on(Direction::West), on(Direction::East)),
            (on(Direction::Down), on(Direction::Up)),
            (on(Direction::North), on(Direction::South)),
        ];
        let thick = |i: usize| match edge[i] {
            0.25 => (0.2, 0.25),
            far => (far, far + 0.05),
        };
        let strip = |axis: usize, (low, high): (f32, f32)| {
            let mut b = [0.0; 6];
            for i in 0..3 {
                (b[i], b[i + 3]) = if i == axis { (low, high) } else { thick(i) };
            }
            b
        };
        let found = links != 0;
        let mut center = !found;
        let mut all = Vec::new();
        for axis in 0..3 {
            let others = (0..3).any(|i| i != axis && (ends[i].0 || ends[i].1));
            let (mut low, mut high) = (0.25, 0.75);
            match ends[axis] {
                (true, true) => (low, high) = (0.0, 1.0),
                (true, false) => {
                    low = 0.0;
                    if others && edge[axis] == 0.25 {
                        high = 0.25;
                    }
                    center |= others && edge[axis] != 0.25;
                }
                (false, true) => {
                    high = 1.0;
                    if others && edge[axis] == 0.75 {
                        low = 0.75;
                    }
                    center |= others && edge[axis] != 0.75;
                }
                (false, false) if found => continue,
                (false, false) => {}
            }
            all.push(strip(axis, (low, high)));
        }
        if center {
            all.push(strip(0, thick(0)));
        }
        all
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}

pub trait Nearby {
    fn wire(&self, side: Direction, color: WireColor) -> Option<u8>;
}

pub fn wire_joins(this: Pipe, other: Pipe, always: bool) -> bool {
    this.family == Family::Structure
        || other.family == Family::Structure
        || this.joins(Neighbour::Pipe(other), always)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wires {
    pub strength: [u8; 4],
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Spread {

    pub send: Vec<(Direction, u8)>,

    pub settle: bool,
}

impl Wires {

    pub fn receive(&mut self, color: WireColor, signal: u8) -> bool {
        let held = &mut self.strength[color.index()];
        if signal != 0 && signal >= *held {
            *held = signal;
            true
        } else {
            false
        }
    }

    pub fn update(&mut self, color: WireColor, broadcast: bool, near: &impl Nearby) -> Spread {
        let mut out = Spread::default();
        let i = color.index();
        if broadcast {
            self.receive(color, SOURCE);
        } else {

            let best = Direction::ALL
                .into_iter()
                .filter_map(|side| near.wire(side, color))
                .map(|s| s.saturating_sub(1))
                .filter(|&s| s != 0)
                .max();
            let found = match best {
                Some(s) => self.receive(color, s),
                None => false,
            };
            if !found && self.strength[i] != 0 {
                self.strength[i] = 0;
                out.settle = true;
            }
        }

        if self.strength[i] > 1 {
            for side in Direction::ALL {
                if near.wire(side, color).is_some() {
                    out.send.push((side, self.strength[i] - 1));
                }
            }
        }
        out
    }
}
