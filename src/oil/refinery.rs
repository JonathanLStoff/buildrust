use crate::power::{self, Power};
use rekkit_core::fluid::{FluidStack, FluidTank};
use serde::{Deserialize, Serialize};

const ID: &str = "buildrust:refinery";

pub const TANK_MB: u32 = 4_000;
const OIL: &str = "buildrust:oil";
const FUEL: &str = "buildrust:fuel";

const STAGE_LIMIT: i32 = 300;
const STAGE_WRAP: i32 = 100;

pub const TANK_OFFSETS: [[f32; 3]; 3] = [[-0.25, 0.0, -0.25], [-0.25, 0.0, 0.25], [0.25, 0.0, 0.0]];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub fluid: &'static str,
    pub mb: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RefineryRecipe {
    pub ingredient1: Part,
    pub ingredient2: Option<Part>,
    pub result: Part,
    pub energy: f32,
    pub delay: i64,
}

pub const RECIPES: &[RefineryRecipe] = &[RefineryRecipe {
    ingredient1: Part { fluid: OIL, mb: 1 },
    ingredient2: None,
    result: Part { fluid: FUEL, mb: 1 },
    energy: 12.0,
    delay: 1,
}];

fn find(a: Option<&str>, b: Option<&str>) -> Option<&'static RefineryRecipe> {
    RECIPES.iter().find(|recipe| match recipe.ingredient2 {
        None => a == Some(recipe.ingredient1.fluid) || b == Some(recipe.ingredient1.fluid),
        Some(second) => match (a, b) {
            (Some(x), Some(y)) => {
                (x == recipe.ingredient1.fluid && y == second.fluid)
                    || (x == second.fluid && y == recipe.ingredient1.fluid)
            }
            _ => false,
        },
    })
}

fn held(tank: &FluidTank) -> Option<String> {
    tank.fluid_id().map(String::from)
}

fn holds(tank: &FluidTank, part: Part) -> bool {
    held(tank).as_deref() == Some(part.fluid) && tank.amount_mb() >= part.mb
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Refinery {
    pub ingredient1: FluidTank,
    pub ingredient2: FluidTank,
    pub result: FluidTank,

    pub filters: [Option<String>; 2],

    pub animation_speed: f32,

    pub animation_stage: i32,

    last_work: i64,

    #[serde(skip)]
    pub power: Power,
}

impl Default for Refinery {
    fn default() -> Self {
        Self::new()
    }
}

impl Refinery {

    pub fn new() -> Self {
        Self {
            ingredient1: FluidTank::new(TANK_MB),
            ingredient2: FluidTank::new(TANK_MB),
            result: FluidTank::new(TANK_MB),
            filters: [None, None],
            animation_speed: 1.0,
            animation_stage: 0,
            last_work: 0,
            power: Power::default(),
        }
    }

    pub fn tick(&mut self, now: i64) -> bool {
        let config = power::config(ID).expect("the refinery has a power config");
        let active = self.step(now);
        self.power.fade(&config, now);
        active
    }

    fn step(&mut self, now: i64) -> bool {
        let Some(recipe) = find(
            held(&self.ingredient1).as_deref(),
            held(&self.ingredient2).as_deref(),
        ) else {
            self.decrease_animation();
            return false;
        };

        let room = self.result.fill(
            FluidStack::new(recipe.result.fluid, recipe.result.mb),
            false,
        ) == recipe.result.mb;
        let stocked = self.contains(recipe.ingredient1)
            && recipe.ingredient2.is_none_or(|part| self.contains(part));
        if !room || !stocked {
            self.decrease_animation();
            return false;
        }
        if self.power.stored >= recipe.energy {
            self.increase_animation();
        } else {
            self.decrease_animation();
        }
        if now >= self.last_work + recipe.delay {
            self.last_work = now;
            if self.power.spend(recipe.energy, recipe.energy) != 0.0 {
                let consumed = self.consume(recipe.ingredient1)
                    && recipe.ingredient2.is_none_or(|part| self.consume(part));
                if consumed {
                    self.result
                        .fill(FluidStack::new(recipe.result.fluid, recipe.result.mb), true);
                }
            }
        }
        true
    }

    fn contains(&self, part: Part) -> bool {
        holds(&self.ingredient1, part) || holds(&self.ingredient2, part)
    }

    fn consume(&mut self, part: Part) -> bool {
        let tank = if holds(&self.ingredient1, part) {
            &mut self.ingredient1
        } else if holds(&self.ingredient2, part) {
            &mut self.ingredient2
        } else {
            return false;
        };
        tank.drain(part.mb, true);
        true
    }

    pub fn takes(&self, slot: usize, fluid: &str) -> bool {
        self.filters.iter().all(Option::is_none) || self.filters[slot].as_deref() == Some(fluid)
    }

    pub fn product(&self) -> Option<&'static str> {
        let [a, b] = &self.filters;
        find(a.as_deref(), b.as_deref()).map(|recipe| recipe.result.fluid)
    }

    pub fn set_filter(&mut self, slot: usize, fluid: Option<&str>) {
        if let Some(filter) = self.filters.get_mut(slot) {
            *filter = fluid.map(String::from);
        }
    }

    pub fn fluid_stages(&self) -> [Option<usize>; 3] {
        [
            fluid_stage(self.ingredient1.amount_mb()),
            fluid_stage(self.ingredient2.amount_mb()),
            fluid_stage(self.result.amount_mb()),
        ]
    }

    pub fn increase_animation(&mut self) {
        if self.animation_speed < 2.0 {
            self.animation_speed = 2.0;
        } else if self.animation_speed <= 5.0 {
            self.animation_speed = (f64::from(self.animation_speed) + 0.1) as f32;
        }
        self.advance(self.animation_speed);
    }

    pub fn decrease_animation(&mut self) {
        if self.animation_speed >= 1.0 {
            self.animation_speed = (f64::from(self.animation_speed) - 0.1) as f32;
            self.advance(self.animation_speed);
        } else if self.animation_stage > 0 {
            self.animation_stage -= 1;
        }
    }

    pub fn simple_animation(&mut self) {
        if self.animation_speed > 1.0 {
            self.advance(self.animation_speed);
        } else if self.animation_stage > 0 {
            self.animation_stage -= 1;
        }
    }

    fn advance(&mut self, by: f32) {
        self.animation_stage = (self.animation_stage as f32 + by) as i32;
        if self.animation_stage > STAGE_LIMIT {
            self.animation_stage = STAGE_WRAP;
        }
    }
}

fn fluid_stage(amount: u32) -> Option<usize> {
    if amount == 0 {
        return None;
    }
    Some((amount as f32 / TANK_MB as f32 * 99.0) as usize)
}

pub fn magnet_model(speed: f32) -> usize {
    if speed <= 1.0 {
        0
    } else if speed <= 2.5 {
        1
    } else if speed <= 4.5 {
        2
    } else {
        3
    }
}

pub fn magnet_offsets(stage: i32) -> [[f32; 3]; 2] {
    let anim = stage as f32;
    let (up, across) = if anim <= 100.0 {
        (0.75 * anim / 100.0, 0.0)
    } else if anim <= 200.0 {
        (
            0.75 - 0.75 * (anim - 100.0) / 100.0,
            0.75 * (anim - 100.0) / 100.0,
        )
    } else {
        (
            0.75 * (anim - 200.0) / 100.0,
            0.75 - 0.75 * (anim - 200.0) / 100.0,
        )
    };
    [[0.0, up, 0.0], [0.0, across, 0.75]]
}
