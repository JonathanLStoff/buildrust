use crate::power::{self, Power};
use rekkit_core::grid::BlockPos;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

const ID: &str = "buildrust:laser";

const REACH: i32 = 5;

const SEARCH_EVERY: i64 = 10;

const UPDATE_EVERY: i64 = 10;

const MJ_PER_TICK: f32 = 4.0;

const REQUEST: i32 = 25;

const WAKE_AT: f32 = 200.0;

const HEAD_OUT: f64 = 0.3;

const AVERAGING: usize = 100;

const UNIT: u32 = 1 << 24;

pub trait Around {

    fn now(&self) -> i64;

    fn has_work(&self, pos: BlockPos) -> bool;

    fn random(&self, n: u32) -> u32;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ends {
    pub head: (f64, f64, f64),
    pub tail: (f64, f64, f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Beam {

    Keep,

    Remove,

    Show { ends: Option<Ends> },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {

    pub give: Option<(BlockPos, f32)>,
    pub beam: Beam,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Texture {
    Laser1,
    Laser2,
    Laser3,
    Laser4,
}

pub fn texture_for(average: f32) -> Texture {
    if average <= 1.0 {
        Texture::Laser1
    } else if average <= 2.0 {
        Texture::Laser2
    } else if average <= 3.0 {
        Texture::Laser3
    } else {
        Texture::Laser4
    }
}

pub fn search_box(facing: Direction, pos: BlockPos) -> (BlockPos, BlockPos) {
    let BlockPos(x, y, z) = pos;
    let mut lo = [x - REACH, y - REACH, z - REACH];
    let mut hi = [x + REACH, y + REACH, z + REACH];
    match facing {
        Direction::West => hi[0] = x,
        Direction::East => lo[0] = x,
        Direction::Down => hi[1] = y,
        Direction::Up => lo[1] = y,
        Direction::North => hi[2] = z,
        Direction::South => lo[2] = z,
    }
    (
        BlockPos::new(lo[0], lo[1], lo[2]),
        BlockPos::new(hi[0], hi[1], hi[2]),
    )
}

fn unit<W: Around>(world: &W) -> f64 {
    f64::from(world.random(UNIT)) / f64::from(UNIT)
}

fn due(last: &mut i64, now: i64, every: i64) -> bool {
    if now < *last {
        *last = now;
    }
    if *last + every <= now {
        *last = now;
        true
    } else {
        false
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Laser {

    pub pos: BlockPos,

    pub facing: Direction,

    pub target: Option<BlockPos>,

    pub searched_at: i64,

    pub updated_at: i64,

    #[serde(skip)]
    pub beam: bool,

    #[serde(skip)]
    pub power: Power,

    #[serde(skip)]
    samples: Vec<f32>,
    #[serde(skip)]
    next_sample: usize,
    #[serde(skip)]
    sum: f32,
}

impl Laser {

    pub fn new(pos: BlockPos, facing: Direction) -> Self {
        Self {
            pos,
            facing,
            target: None,
            searched_at: 0,
            updated_at: 0,
            beam: false,
            power: Power::default(),
            samples: Vec::new(),
            next_sample: 0,
            sum: 0.0,
        }
    }

    pub fn tick<W: Around>(&mut self, world: &W) -> Step {
        let now = world.now();
        let config = power::config(ID).expect("the laser has a power config");
        let step = self.step(world, now);
        self.power.fade(&config, now);
        step
    }

    fn step<W: Around>(&mut self, world: &W, now: i64) -> Step {
        if self.power.stored <= 0.0 {
            return self.remove();
        }
        let valid = self.target.is_some_and(|at| world.has_work(at));
        if !valid && due(&mut self.searched_at, now, SEARCH_EVERY) {
            self.find(world);
        }
        let Some(target) = self.target.filter(|&at| world.has_work(at)) else {
            return self.remove();
        };
        let created = !self.beam;
        self.beam = true;
        let ends = due(&mut self.updated_at, now, UPDATE_EVERY).then(|| self.ends(world, target));
        let mj = self.power.spend(0.0, MJ_PER_TICK);
        self.push_power(mj);
        let beam = if created || ends.is_some() {
            Beam::Show { ends }
        } else {
            Beam::Keep
        };
        Step {
            give: Some((target, mj)),
            beam,
        }
    }

    fn find<W: Around>(&mut self, world: &W) {
        let (lo, hi) = search_box(self.facing, self.pos);
        let mut found = Vec::new();
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    let at = BlockPos::new(x, y, z);
                    if world.has_work(at) {
                        found.push(at);
                    }
                }
            }
        }
        if !found.is_empty() {
            let pick = world.random(found.len() as u32) as usize;
            self.target = Some(found[pick]);
        }
    }

    fn ends<W: Around>(&self, world: &W, target: BlockPos) -> Ends {
        let (dx, dy, dz) = match self.facing {
            Direction::West => (-HEAD_OUT, 0.0, 0.0),
            Direction::East => (HEAD_OUT, 0.0, 0.0),
            Direction::Down => (0.0, -HEAD_OUT, 0.0),
            Direction::Up => (0.0, HEAD_OUT, 0.0),
            Direction::North => (0.0, 0.0, -HEAD_OUT),
            Direction::South => (0.0, 0.0, HEAD_OUT),
        };
        let BlockPos(x, y, z) = self.pos;
        let head = (
            f64::from(x) + 0.5 + dx,
            f64::from(y) + 0.5 + dy,
            f64::from(z) + 0.5 + dz,
        );
        let BlockPos(tx, ty, tz) = target;

        let jitter_x = (unit(world) - 0.5) / 5.0;
        let jitter_z = (unit(world) - 0.5) / 5.0;
        let tail = (
            f64::from(tx) + 0.475 + jitter_x,
            f64::from(ty) + 0.5625,
            f64::from(tz) + 0.475 + jitter_z,
        );
        Ends { head, tail }
    }

    fn remove(&mut self) -> Step {
        let beam = if self.beam { Beam::Remove } else { Beam::Keep };
        self.beam = false;
        Step { give: None, beam }
    }

    fn push_power(&mut self, mj: f32) {
        if self.samples.len() != AVERAGING {
            self.samples = vec![0.0; AVERAGING];
            self.next_sample = 0;
            self.sum = 0.0;
        }
        self.sum = self.sum - self.samples[self.next_sample] + mj;
        self.samples[self.next_sample] = mj;
        self.next_sample = (self.next_sample + 1) % AVERAGING;
    }

    pub fn average(&self) -> f32 {
        self.sum / AVERAGING as f32
    }

    pub fn texture(&self) -> Texture {
        texture_for(self.average())
    }

    pub fn power_request(&self) -> i32 {
        if !self.beam && self.power.stored >= WAKE_AT {
            0
        } else {
            REQUEST
        }
    }
}
