use super::filler_patterns::{from_grid, Cell, Pattern, Step};
use crate::power::Power;
use serde::{Deserialize, Serialize};

pub const ID: &str = "buildrust:filler";

pub const STEP_MJ: f32 = 25.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Idle,
    Place([i32; 3]),
    Break([i32; 3]),

    Done,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Filler {
    #[serde(skip)]
    pub power: Power,

    pub pattern: Option<Pattern>,

    pub area: Option<([i32; 3], [i32; 3])>,
    pub done: bool,

    #[serde(default)]
    pub work_at: i64,
}

impl Filler {

    pub fn set_recipe(&mut self, grid: &[Option<&str>; 9]) {
        let pattern = from_grid(grid);
        if pattern != self.pattern {
            self.pattern = pattern;
            self.done = pattern.is_none();
        }
    }

    pub fn tick(&mut self, base: [i32; 3], at: &dyn Fn([i32; 3]) -> Cell, has_stack: bool) -> Act {
        let Some(area) = self.area else {
            self.done = true;
            return Act::Idle;
        };
        let Some(pattern) = self.pattern.filter(|_| !self.done) else {
            return Act::Idle;
        };
        let act = match pattern.next(base, area, at) {
            Step::Done => {
                self.done = true;
                return Act::Done;
            }
            Step::Place(p) if has_stack => Act::Place(p),
            Step::Place(_) => return Act::Idle,
            Step::Break(p) => Act::Break(p),
        };
        if self.power.spend(STEP_MJ, STEP_MJ) >= STEP_MJ {
            act
        } else {
            Act::Idle
        }
    }
}
