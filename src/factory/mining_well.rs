use crate::power::{self, Power};
use rekkit_core::grid::BlockPos;
use serde::{Deserialize, Serialize};

const ID: &str = "buildrust:mining_well";

const MJ_PER_OPERATION: f32 = 25.0;

const LATENCY: i64 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {

    Floor,

    Pipe,

    Soft,

    Changeable,

    Unchangeable,
}

pub trait Around {

    fn now(&self) -> i64;

    fn cell_at(&self, pos: BlockPos) -> Cell;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,

    Dig {
        at: BlockPos,
        drops: bool,
    },

    Stop,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MiningWell {

    pub pos: BlockPos,

    #[serde(skip, default = "digging")]
    pub digging: bool,

    #[serde(skip)]
    pub power: Power,

    #[serde(skip)]
    pub last_work: i64,
}

fn digging() -> bool {
    true
}

impl MiningWell {

    pub fn new(pos: BlockPos) -> Self {
        Self {
            pos,
            digging: true,
            power: Power::default(),
            last_work: 0,
        }
    }

    pub fn tick<W: Around>(&mut self, world: &W) -> Action {
        let now = world.now();
        let config = power::config(ID).expect("the mining well has a power config");
        let action =
            if self.power.works(&config) && crate::power::due(&mut self.last_work, now, LATENCY) {
                self.step(world)
            } else {
                Action::Nothing
            };
        self.power.fade(&config, now);
        action
    }

    fn step<W: Around>(&mut self, world: &W) -> Action {

        if self.power.spend(MJ_PER_OPERATION, MJ_PER_OPERATION) != MJ_PER_OPERATION {
            return Action::Nothing;
        }
        if !self.digging {
            return Action::Nothing;
        }
        let BlockPos(x, y, z) = self.pos;
        let mut depth = y - 1;
        let mut cell = world.cell_at(BlockPos::new(x, depth, z));
        while cell == Cell::Pipe {
            depth -= 1;
            cell = world.cell_at(BlockPos::new(x, depth, z));
        }
        let at = BlockPos::new(x, depth, z);
        match cell {
            Cell::Soft => Action::Dig { at, drops: false },
            Cell::Changeable => Action::Dig { at, drops: true },

            _ => {
                self.digging = false;
                Action::Stop
            }
        }
    }
}
