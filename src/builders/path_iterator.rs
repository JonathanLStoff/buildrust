use super::architect::{Blueprint, Dir};
use super::builder::{turns, Around, Builder};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub type Area = ([i32; 3], [i32; 3]);

pub fn collision(left: Area, right: Area) -> bool {
    (0..3).all(|i| left.0[i] <= right.1[i] && left.1[i] >= right.0[i])
}

pub fn bounds(bp: &Blueprint, at: [i32; 3]) -> Area {
    let min = [0, 1, 2].map(|i| at[i] - bp.anchor[i]);
    let max = [0, 1, 2].map(|i| min[i] + bp.size[i] - 1);
    (min, max)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathIterator {

    pub to: [i32; 3],

    pub at: [f32; 3],

    pub step: [f64; 3],

    pub dir: Dir,

    pub last: f64,

    pub old_box: Option<Area>,

    pub rest: VecDeque<[i32; 3]>,
}

impl PathIterator {

    pub fn new(from: [i32; 3], mut path: VecDeque<[i32; 3]>) -> Option<Self> {
        let to = path.pop_front()?;
        let d = [0, 1, 2].map(|i| f64::from(to[i] - from[i]));
        let size = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();

        let dir = if d[0].abs() > d[2].abs() {
            if d[0] > 0.0 {
                Dir::East
            } else {
                Dir::West
            }
        } else if d[2] > 0.0 {
            Dir::South
        } else {
            Dir::North
        };
        let mut it = PathIterator {
            to,
            at: from.map(|v| v as f32),
            step: d.map(|v| v / size / 10.0),
            dir,
            last: 0.0,
            old_box: None,
            rest: path,
        };
        it.last = it.distance();
        Some(it)
    }

    fn distance(&self) -> f64 {
        let sq = |i: usize| {
            let e = self.at[i] - self.to[i] as f32;
            e * e
        };
        f64::from(sq(0) + sq(1) + sq(2))
    }

    pub fn next(&mut self, bp: &Blueprint, around: &dyn Around) -> Option<Builder> {
        let placed = bp.turned(turns(self.dir));
        loop {

            let at = self.at.map(|v| (v + 0.5).floor() as i32);
            let area = bounds(&placed, at);
            let free = match self.old_box {
                None => true,
                Some(old) => !collision(old, area),
            };
            if free {
                self.old_box = Some(area);
                return Some(Builder::new(&placed, at, around));
            }

            let here = self.at;
            self.at = [0, 1, 2].map(|i| (f64::from(here[i]) + self.step[i]) as f32);
            let d = self.distance();
            if d > self.last {
                return None;
            }
            self.last = d;
        }
    }

    pub fn iterate(self) -> Option<Self> {
        let mut next = Self::new(self.to, self.rest)?;
        next.old_box = self.old_box;
        Some(next)
    }
}
