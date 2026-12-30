use crate::power::{self, Power};
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::grid::BlockPos;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const ID: &str = "buildrust:pump";

pub const TANK_MB: u32 = 1_000;

const BLOCK_MB: u32 = 1_000;

const MJ_PER_BLOCK: f32 = 10.0;

pub const TUBE_SPEED: f64 = 0.01;

const RESCAN_EVERY: i64 = 100;

const RADIUS_SQ: i32 = 4_096;

const WATER: &str = "minecraft:water";

pub trait Around {

    type Block: Copy + PartialEq;

    fn bottom(&self) -> i32;

    fn now(&self) -> i64;

    fn block_at(&self, pos: BlockPos) -> Option<Self::Block>;

    fn fluid_at(&self, pos: BlockPos) -> Option<&'static str>;

    fn is_source(&self, pos: BlockPos) -> bool;

    fn consume_water_sources(&self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Nothing,

    Lower(f64),

    Take {
        at: BlockPos,
        clear: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pump {

    pub pos: BlockPos,

    pub tube: f64,

    pub aim_y: i32,
    pub tank: FluidTank,

    #[serde(skip)]
    blocks: BTreeMap<i32, VecDeque<BlockPos>>,

    #[serde(skip)]
    pub power: Power,
}

struct Flood<B> {

    id: Option<B>,
    marked: BTreeSet<BlockPos>,

    found: BTreeSet<BlockPos>,

    layer: i32,
}

fn pumpable<W: Around>(world: &W, at: BlockPos) -> bool {
    world.fluid_at(at).is_some() && world.is_source(at)
}

impl Pump {

    pub fn new(pos: BlockPos, tube: f64) -> Self {
        Self {
            pos,
            tube,
            aim_y: pos.1,
            tank: FluidTank::new(TANK_MB),
            blocks: BTreeMap::new(),
            power: Power::default(),
        }
    }

    pub fn active(&self) -> bool {
        self.peek().is_some()
    }

    pub fn tick<W: Around>(&mut self, world: &W) -> Action {
        let now = world.now();
        let config = power::config(ID).expect("the pump has a power config");
        let action = self.step(world, now);
        self.power.fade(&config, now);
        action
    }

    fn step<W: Around>(&mut self, world: &W, now: i64) -> Action {
        if self.tube - f64::from(self.aim_y) > TUBE_SPEED {
            self.tube -= TUBE_SPEED;
            return Action::Lower(self.tube);
        }
        if self.tank.amount_mb() > 0 {
            return Action::Nothing;
        }
        match self.peek() {
            Some(top) if pumpable(world, top) => self.take(world, top),
            _ => {
                if now % RESCAN_EVERY == 0 {
                    self.rescan(world);
                }
                Action::Nothing
            }
        }
    }

    fn take<W: Around>(&mut self, world: &W, top: BlockPos) -> Action {
        let Some(fluid) = world.fluid_at(top) else {
            return Action::Nothing;
        };
        if self.tank.fill(FluidStack::new(fluid, BLOCK_MB), false) != BLOCK_MB {
            return Action::Nothing;
        }
        if self.power.spend(MJ_PER_BLOCK, MJ_PER_BLOCK) != MJ_PER_BLOCK {
            return Action::Nothing;
        }

        let at = self.pop().unwrap_or(top);
        let clear = fluid != WATER || world.consume_water_sources();
        self.tank.fill(FluidStack::new(fluid, BLOCK_MB), true);
        Action::Take { at, clear }
    }

    fn rescan<W: Around>(&mut self, world: &W) {
        let BlockPos(x, _, z) = self.pos;
        self.flood(world, BlockPos::new(x, self.aim_y, z));
        if self.peek().is_some() {
            return;
        }
        for y in (world.bottom()..self.pos.1).rev() {
            let at = BlockPos::new(x, y, z);
            if world.fluid_at(at).is_some() {
                self.aim_y = y;
                return;
            }

            if world.block_at(at).is_some() {
                return;
            }
        }
    }

    fn flood<W: Around>(&mut self, world: &W, start: BlockPos) {
        self.blocks.entry(start.1).or_default();
        if world.fluid_at(start).is_none() {
            return;
        }
        let mut flood = Flood {
            id: world.block_at(start),
            marked: BTreeSet::new(),
            found: BTreeSet::new(),
            layer: start.1,
        };
        self.add(world, start, &mut flood);
        while !flood.found.is_empty() {
            let visit = std::mem::take(&mut flood.found);
            for index in visit {
                let BlockPos(i, j, k) = index;
                for next in [
                    BlockPos::new(i + 1, j, k),
                    BlockPos::new(i - 1, j, k),
                    BlockPos::new(i, j, k + 1),
                    BlockPos::new(i, j, k - 1),
                ] {
                    self.add(world, next, &mut flood);
                }
                flood.layer = j + 1;
                self.blocks.entry(flood.layer).or_default();
                self.add(world, BlockPos::new(i, j + 1, k), &mut flood);
            }
        }
    }

    fn add<W: Around>(&mut self, world: &W, at: BlockPos, flood: &mut Flood<W::Block>) {
        if world.block_at(at) != flood.id || !flood.marked.insert(at) {
            return;
        }
        let BlockPos(x, _, z) = at;
        let BlockPos(l, _, n) = self.pos;
        if (x - l) * (x - l) + (z - n) * (z - n) > RADIUS_SQ {
            return;
        }
        if pumpable(world, at) {
            self.blocks.entry(flood.layer).or_default().push_front(at);
        }
        if world.fluid_at(at).is_some() {
            flood.found.insert(at);
        }
    }

    fn peek(&self) -> Option<BlockPos> {
        self.blocks
            .iter()
            .rev()
            .find(|(_, list)| !list.is_empty())
            .and_then(|(_, list)| list.back().copied())
    }

    fn pop(&mut self) -> Option<BlockPos> {
        let y = *self
            .blocks
            .iter()
            .rev()
            .find(|(_, list)| !list.is_empty())?
            .0;
        let list = self.blocks.get_mut(&y)?;
        let at = list.pop_front();
        if list.is_empty() {
            self.blocks.remove(&y);
        }
        at
    }

    pub fn offer(&mut self, accept: impl FnOnce(&str, u32) -> u32) -> u32 {
        let Some(fluid) = self.tank.fluid_id().map(String::from) else {
            return 0;
        };
        let moved = accept(&fluid, self.tank.amount_mb());
        if moved > 0 {
            self.tank.drain(moved, true);
        }
        moved
    }
}
