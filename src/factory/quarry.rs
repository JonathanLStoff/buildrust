use super::quarry_area::Area;
use crate::power::{self, Config, Power, QUARRY_FRAME};
use rekkit_core::grid::BlockPos;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};

const ID: &str = "buildrust:quarry";

pub const MJ_PER_FRAME: f32 = 25.0;

pub const MJ_PER_DIG: f32 = 60.0;

const MOVE_BASE_MJ: f32 = 2.0;
const MOVE_STORED_DIVISOR: f32 = 500.0;

const SPEED_BASE: f64 = 0.1;
const SPEED_ENERGY_DIVISOR: f64 = 200.0;

pub trait Around {

    fn now(&self) -> i64;

    fn bottom(&self) -> i32;

    fn can_change(&self, at: BlockPos) -> bool;

    fn is_soft(&self, at: BlockPos) -> bool;

    fn is_frame(&self, at: BlockPos) -> bool;

    fn chunk_depth(&self) -> Option<i32>;

    fn can_dig(&self, at: BlockPos) -> bool {
        self.can_change(at) && !self.is_soft(at)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Nothing,

    Clear(BlockPos),

    Place(BlockPos),

    Dig(BlockPos),

    MoveHead([f64; 3]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {

    Idle,

    Clearing,

    Framing,

    Digging,
}

pub fn move_energy(stored: f32) -> f32 {
    MOVE_BASE_MJ + stored / MOVE_STORED_DIVISOR
}

pub fn head_speed(energy: f32) -> f64 {
    SPEED_BASE + f64::from(energy) / SPEED_ENERGY_DIVISOR
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Quarry {

    pub pos: BlockPos,

    pub facing: Direction,

    pub area: Area,

    alive: bool,
    pub stage: Stage,

    cursor: usize,

    #[serde(skip)]
    visit: VecDeque<BlockPos>,

    pub target: BlockPos,

    pub head: [f64; 3],

    heading: f64,

    pub in_process: bool,
    moving_h: bool,
    moving_v: bool,

    #[serde(skip)]
    pub power: Power,
}

impl Quarry {

    pub fn new(pos: BlockPos, facing: Direction) -> Self {
        let BlockPos(x, y, z) = pos;
        Self {
            pos,
            facing,
            area: Area::default_behind(pos, facing),
            alive: false,
            stage: Stage::Idle,
            cursor: 0,
            visit: VecDeque::new(),
            target: pos,
            head: [f64::from(x), f64::from(y), f64::from(z)],
            heading: 0.0,
            in_process: false,
            moving_h: false,
            moving_v: false,
            power: Power::default(),
        }
    }

    pub fn alive(&self) -> bool {
        self.alive
    }

    pub fn config(&self) -> Config {
        match self.stage {
            Stage::Clearing | Stage::Framing => QUARRY_FRAME,
            _ => power::config(ID).expect("the quarry has a power config"),
        }
    }

    pub fn start<W: Around>(&mut self, world: &W, marks: Option<(BlockPos, BlockPos)>) {
        self.visit.clear();
        let Some(depth) = world.chunk_depth() else {
            self.alive = false;
            self.stage = Stage::Idle;
            return;
        };
        self.alive = true;
        self.area = marks
            .and_then(|(a, b)| Area::from_marks(a, b, depth))
            .unwrap_or_else(|| Area::default_behind(self.pos, self.facing));
        self.stage = Stage::Clearing;
        self.cursor = 0;
    }

    pub fn rebuild(&mut self) {
        if self.alive {
            self.stage = Stage::Clearing;
            self.cursor = 0;
        }
    }

    pub fn tick<W: Around>(&mut self, world: &W) -> Action {
        let now = world.now();
        let action = self.step(world);
        let config = self.config();
        self.power.fade(&config, now);
        action
    }

    fn step<W: Around>(&mut self, world: &W) -> Action {
        if !self.alive {
            return Action::Nothing;
        }
        if self.in_process {
            return self.drive_head(world);
        }
        match self.stage {
            Stage::Idle => Action::Nothing,
            Stage::Clearing | Stage::Framing => self.build(world),
            Stage::Digging => self.dig(world),
        }
    }

    fn drive_head<W: Around>(&mut self, world: &W) -> Action {
        let energy = move_energy(self.power.stored);
        let used = self.power.spend(energy, energy);
        if used <= 0.0 {
            return Action::Nothing;
        }
        match self.move_head(world, head_speed(used)) {
            Some(at) => Action::Dig(at),
            None => Action::MoveHead(self.head),
        }
    }

    fn move_head<W: Around>(&mut self, world: &W, speed: f64) -> Option<BlockPos> {
        let BlockPos(tx, ty, tz) = self.target;
        let (tx, ty, tz) = (f64::from(tx), f64::from(ty), f64::from(tz));
        let [mut x, mut y, mut z] = self.head;
        let mut dig = None;
        if self.moving_h {
            if (tx - x).abs() < speed * 2.0 && (tz - z).abs() < speed * 2.0 {
                x = tx;
                z = tz;
                self.moving_h = false;
                if !self.moving_v {
                    dig = self.position_reached(world);
                    y = ty;
                }
            } else {
                x += self.heading.cos() * speed;
                z += self.heading.sin() * speed;
            }
        }
        if self.moving_v {
            if (ty - y).abs() < speed * 2.0 {
                y = ty;
                self.moving_v = false;
                if !self.moving_h {
                    dig = self.position_reached(world);
                    x = tx;
                    z = tz;
                }
            } else if ty > y {
                y += speed;
            } else {
                y -= speed;
            }
        }
        self.head = [x, y, z];
        dig
    }

    fn position_reached<W: Around>(&mut self, world: &W) -> Option<BlockPos> {
        self.in_process = false;
        let BlockPos(x, y, z) = self.target;
        let at = BlockPos::new(x, y - 1, z);
        world.can_dig(at).then_some(at)
    }

    fn dig<W: Around>(&mut self, world: &W) -> Action {
        if self.power.spend(MJ_PER_DIG, MJ_PER_DIG) != MJ_PER_DIG {
            return Action::Nothing;
        }

        let Area { min, max } = self.area;
        let within = |at: f64, low: i32, high: i32| f64::from(low) <= at && at <= f64::from(high);
        if !within(self.head[0], min.0, max.0) || !within(self.head[2], min.2, max.2) {
            self.head = [min.0 + 1, self.pos.1 + 2, min.2 + 1].map(f64::from);
        }
        if !self.find_target(world) {
            let BlockPos(x, _, z) = self.area.min;
            self.target = BlockPos::new(x + 1, self.pos.1 + 2, z + 1);
            self.stage = Stage::Idle;
        }
        let [hx, _, hz] = self.head;
        let BlockPos(tx, _, tz) = self.target;
        self.heading = (f64::from(tz) - hz).atan2(f64::from(tx) - hx);
        self.in_process = true;
        self.moving_h = true;
        self.moving_v = true;
        Action::Nothing
    }

    fn build<W: Around>(&mut self, world: &W) -> Action {
        let framing = self.stage == Stage::Framing;
        let cells = if framing {
            self.area.frame(self.pos.1)
        } else {
            self.area.cells(self.pos.1)
        };
        let mut next = self.cursor;
        while next < cells.len() && !self.needs_work(world, cells[next], framing) {
            next += 1;
        }
        if next == cells.len() {
            self.stage = if framing {
                Stage::Digging
            } else {
                Stage::Framing
            };
            self.cursor = 0;
            return Action::Nothing;
        }
        self.cursor = next;
        if self.power.spend(MJ_PER_FRAME, MJ_PER_FRAME) != MJ_PER_FRAME {
            return Action::Nothing;
        }
        let at = cells[next];
        if framing {
            Action::Place(at)
        } else {
            Action::Clear(at)
        }
    }

    fn needs_work<W: Around>(&self, world: &W, at: BlockPos, framing: bool) -> bool {
        let stays = world.is_frame(at) || !framing && world.is_soft(at);
        world.can_change(at) && !stays
    }

    fn create_visit<W: Around>(&mut self, world: &W) {
        self.visit.clear();
        let (sx, _, sz) = self.area.size();
        let cap = (sz * sx * 2) as usize;
        let mut blocked = BTreeSet::new();
        for y in (world.bottom()..=self.pos.1 + 3).rev() {
            let mut xs: Vec<i32> = (0..sx - 2).collect();
            let odd = y.rem_euclid(2);
            if odd != 0 {
                xs.reverse();
            }
            for x in xs {
                let mut zs: Vec<i32> = (0..sz - 2).collect();
                if x % 2 != odd {
                    zs.reverse();
                }
                for z in zs {
                    if blocked.contains(&(x, z)) {
                        continue;
                    }
                    let at = BlockPos::new(self.area.min.0 + x + 1, y, self.area.min.2 + z + 1);
                    if !world.can_change(at) {
                        blocked.insert((x, z));
                    } else if !world.is_soft(at) {
                        self.visit.push_back(at);
                    }
                    if self.visit.len() > cap {
                        return;
                    }
                }
            }
        }
    }

    fn find_target<W: Around>(&mut self, world: &W) -> bool {
        loop {
            if self.visit.is_empty() {
                self.create_visit(world);
            }
            let Some(at) = self.visit.pop_front() else {
                return false;
            };
            let top = self.pos.1 + 3;
            let covered = (at.1 + 1..top).any(|y| world.can_dig(BlockPos::new(at.0, y, at.2)));
            if !covered {
                self.target = BlockPos::new(at.0, at.1 + 1, at.2);
                return true;
            }
            self.create_visit(world);
        }
    }
}
