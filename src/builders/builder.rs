use super::architect::{Block, Blueprint, Cell, Dir, Kind};
use crate::power::Power;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const STEP_MJ: f32 = 25.0;

pub trait Around {

    fn block(&self, pos: [i32; 3]) -> Option<Block>;

    fn soft(&self, pos: [i32; 3]) -> bool;

    fn solid(&self, id: &str) -> bool;

    fn is_block(&self, item: &str) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stack {
    pub item: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    Idle,

    Break([i32; 3]),

    Place {
        pos: [i32; 3],
        cell: Cell,
        item: String,
    },

    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub pos: [i32; 3],
    pub cell: Cell,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Builder {
    #[serde(skip)]
    pub power: Power,
    pub kind: Kind,

    pub clear: VecDeque<Target>,

    pub primary: VecDeque<Target>,

    pub secondary: VecDeque<Target>,
    pub done: bool,
}

pub fn turns(dir: Dir) -> u8 {
    match dir {
        Dir::East => 0,
        Dir::South => 1,
        Dir::West => 2,
        Dir::North => 3,
    }
}

impl Builder {

    pub fn new(bp: &Blueprint, at: [i32; 3], around: &dyn Around) -> Self {
        let [sx, sy, sz] = bp.size;
        let pos = |i: i32, j: i32, k: i32| {
            [
                i + at[0] - bp.anchor[0],
                j + at[1] - bp.anchor[1],
                k + at[2] - bp.anchor[2],
            ]
        };
        let mut b = Builder {
            power: Power::default(),
            kind: bp.kind,
            clear: VecDeque::new(),
            primary: VecDeque::new(),
            secondary: VecDeque::new(),
            done: false,
        };
        for j in (0..sy).rev() {
            for i in 0..sx {
                for k in 0..sz {
                    let cell = bp.cell([i, j, k]).clone();
                    if bp.kind == Kind::Blueprint || cell == Cell::Empty {
                        b.clear.push_back(Target {
                            pos: pos(i, j, k),
                            cell,
                        });
                    }
                }
            }
        }
        for j in 0..sy {
            for i in 0..sx {
                for k in 0..sz {
                    let cell = bp.cell([i, j, k]).clone();
                    let target = Target {
                        pos: pos(i, j, k),
                        cell: cell.clone(),
                    };
                    match (&cell, bp.kind) {
                        (Cell::Empty, Kind::Template) => {}
                        (Cell::Empty, Kind::Blueprint) => b.secondary.push_back(target),
                        (Cell::Full, _) => b.primary.push_back(target),
                        (Cell::Block(block), _) => {
                            if around.solid(&block.id) {
                                b.primary.push_back(target);
                            } else {
                                b.secondary.push_back(target);
                            }
                        }
                    }
                }
            }
        }
        b
    }

    pub fn tick(&mut self, around: &dyn Around, stock: &mut [Option<Stack>]) -> Act {
        if self.done {
            return Act::Done;
        }
        if self.power.spend(STEP_MJ, STEP_MJ) < STEP_MJ {
            return Act::Idle;
        }
        let act = self.next(around, stock);
        self.check_done();
        act
    }

    fn next(&mut self, around: &dyn Around, stock: &mut [Option<Stack>]) -> Act {
        if !self.clear.is_empty() {
            return clear_step(&mut self.clear, around);
        }
        if !self.primary.is_empty() {
            return match self.kind {
                Kind::Template => template_build(&mut self.primary, around, stock),
                Kind::Blueprint => blueprint_build(&mut self.primary, around, stock),
            };
        }
        if !self.secondary.is_empty() {
            return blueprint_build(&mut self.secondary, around, stock);
        }
        Act::Idle
    }

    fn check_done(&mut self) {
        self.done = self.clear.is_empty() && self.primary.is_empty() && self.secondary.is_empty();
    }
}

fn valid(t: &Target, around: &dyn Around) -> bool {
    match &t.cell {
        Cell::Empty => around.soft(t.pos),
        Cell::Full => !around.soft(t.pos),
        Cell::Block(b) => b.ignored() || around.block(t.pos).is_some_and(|found| b.stands(&found)),
    }
}

fn clear_step(list: &mut VecDeque<Target>, around: &dyn Around) -> Act {
    while let Some(t) = list.pop_front() {
        if !valid(&t, around) && !around.soft(t.pos) {
            return Act::Break(t.pos);
        }
    }
    Act::Idle
}

fn template_build(
    list: &mut VecDeque<Target>,
    around: &dyn Around,
    stock: &mut [Option<Stack>],
) -> Act {
    while let Some(t) = list.front() {
        if valid(t, around) {
            list.pop_front();
            continue;
        }
        let Some(item) = take(stock, &t.cell, around) else {
            return Act::Idle;
        };
        let Some(t) = list.pop_front() else {
            return Act::Idle;
        };
        return Act::Place {
            pos: t.pos,
            cell: t.cell,
            item,
        };
    }
    Act::Idle
}

fn blueprint_build(
    list: &mut VecDeque<Target>,
    around: &dyn Around,
    stock: &mut [Option<Stack>],
) -> Act {
    let mut lacking = VecDeque::new();
    let mut act = Act::Idle;
    while let Some(t) = list.pop_front() {
        if valid(&t, around) {
            continue;
        }
        let item = match &t.cell {
            Cell::Empty => Some(String::new()),
            cell => take(stock, cell, around),
        };
        match item {
            Some(item) => {
                act = Act::Place {
                    pos: t.pos,
                    cell: t.cell,
                    item,
                };
                break;
            }
            None => lacking.push_back(t),
        }
    }
    list.append(&mut lacking);
    act
}

fn take(stock: &mut [Option<Stack>], cell: &Cell, around: &dyn Around) -> Option<String> {
    let mut left = stock.to_vec();
    let needs = match cell {
        Cell::Block(block) => block.needs.as_slice(),
        _ => {
            let any = left.iter().flatten().find(|s| around.is_block(&s.item));
            &[any?.item.clone()]
        }
    };
    for need in needs {
        let holds = |slot: &&mut Option<Stack>| slot.as_ref().is_some_and(|s| s.item == *need);
        let slot = left.iter_mut().find(holds)?;
        *slot = slot.take().filter(|s| s.count > 1).map(|s| Stack {
            count: s.count - 1,
            ..s
        });
    }
    let item = needs.first().cloned().unwrap_or_default();
    stock.clone_from_slice(&left);
    Some(item)
}
