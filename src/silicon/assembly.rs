use super::recipes::{FACADES, FACADE_MJ, FACADE_PIPES, RECIPES};
use rekkit_core::inventory::Inventory;
use serde::{Deserialize, Serialize};

const STRUCTURE_PIPE: &str = "buildrust:pipe_structure_cobblestone";

const FACADE_ITEM: &str = "buildrust:pipe_facade";

pub const SLOTS: usize = 12;

const RECENT: usize = 20;

pub const CRAFT_MJ: f32 = 500.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ledger {

    pub stored: f32,

    pub recent: [f32; RECENT],

    pub tick: usize,
}

impl Ledger {

    fn advance(&mut self) {
        self.tick = (self.tick + 1) % RECENT;
        self.recent[self.tick] = 0.0;
    }

    fn receive(&mut self, mj: f32) {
        self.stored += mj;
        self.recent[self.tick] += mj;
    }

    pub fn average(&self) -> i32 {
        let share = |mj: &f32| (f64::from(*mj) * 100.0 / (RECENT - 1) as f64) as i32;
        self.recent.iter().map(share).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Output {
    Recipe(usize),
    Facade(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    pub item: String,
    pub count: u32,
    pub block: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Craft {
    pub takes: Vec<(usize, u32)>,
    pub product: Product,
}

struct Shape<'a> {

    inputs: Vec<(&'a str, u32)>,
    item: &'a str,
    count: u32,
    mj: f32,
    block: Option<&'a str>,
}

fn shape(output: &Output) -> Option<Shape<'_>> {
    match output {
        Output::Recipe(i) => {
            let recipe = RECIPES.get(*i)?;
            Some(Shape {

                inputs: recipe.inputs.iter().map(|id| (*id, 1)).collect(),
                item: recipe.out,
                count: recipe.count,
                mj: recipe.mj,
                block: None,
            })
        }
        Output::Facade(block) => Some(Shape {
            inputs: vec![(STRUCTURE_PIPE, FACADE_PIPES), (block.as_str(), 1)],
            item: FACADE_ITEM,
            count: FACADES,
            mj: FACADE_MJ,
            block: Some(block.as_str()),
        }),
    }
}

fn held(slots: &Inventory, id: &str) -> u32 {
    slots
        .slots
        .iter()
        .flatten()
        .filter(|s| s.item_id == id)
        .map(|s| s.count)
        .sum()
}

pub fn can_make(slots: &Inventory, output: &Output) -> bool {
    shape(output).is_some_and(|s| s.inputs.iter().all(|&(id, need)| held(slots, id) >= need))
}

pub fn potential_outputs(slots: &Inventory, facade_blocks: &[&str]) -> Vec<Output> {
    (0..RECIPES.len())
        .map(Output::Recipe)
        .chain(
            facade_blocks
                .iter()
                .map(|b| Output::Facade((*b).to_string())),
        )
        .filter(|o| can_make(slots, o))
        .collect()
}

fn take_list(slots: &Inventory, shape: &Shape<'_>) -> Vec<(usize, u32)> {
    let mut left: Vec<u32> = slots
        .slots
        .iter()
        .map(|s| s.as_ref().map_or(0, |s| s.count))
        .collect();
    let mut takes = Vec::new();
    for &(id, need) in &shape.inputs {
        let mut found = 0;
        for (i, slot) in slots.slots.iter().enumerate() {
            if found >= need {
                break;
            }
            if slot.as_ref().is_some_and(|s| s.item_id == id) {
                let take = left[i].min(need - found);
                left[i] -= take;
                found += take;
                if take > 0 {
                    takes.push((i, take));
                }
            }
        }
    }
    takes
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Assembly {

    pub planned: Vec<Output>,

    pub current: Option<Output>,
    pub ledger: Ledger,
}

impl Shape<'_> {
    fn product(&self) -> Product {
        Product {
            item: self.item.to_string(),
            count: self.count,
            block: self.block.map(str::to_string),
        }
    }
}

impl Output {

    pub fn product(&self) -> Option<Product> {
        shape(self).map(|shape| shape.product())
    }
}

impl Assembly {

    pub fn plan(&mut self, output: Output) {
        if self.is_planned(&output) {
            return;
        }
        let running = self.current.as_ref().is_some_and(|c| self.is_planned(c));
        if !running {
            self.current = Some(output.clone());
        }
        self.planned.push(output);
    }

    pub fn unplan(&mut self, output: &Output) {
        if self.is_assembling(output) {
            self.current = None;
        }
        self.planned.retain(|o| o != output);
        if let Some(first) = self.planned.first() {
            self.current = Some(first.clone());
        }
    }

    pub fn click(&mut self, output: Output) {
        if self.is_planned(&output) {
            self.unplan(&output);
        } else {
            self.plan(output);
        }
    }

    pub fn is_planned(&self, output: &Output) -> bool {
        self.planned.contains(output)
    }

    pub fn is_assembling(&self, output: &Output) -> bool {
        self.current.as_ref() == Some(output)
    }

    pub fn set_next(&mut self, slots: &Inventory) {
        let start = self
            .current
            .as_ref()
            .and_then(|c| self.planned.iter().position(|o| o == c))
            .map_or(0, |p| p + 1);
        self.current = self.planned[start..]
            .iter()
            .chain(self.planned.iter())
            .find(|o| can_make(slots, o))
            .cloned();
    }

    pub fn needs_laser(&self) -> bool {
        self.current
            .as_ref()
            .and_then(shape)
            .is_some_and(|s| self.ledger.stored < s.mj)
    }

    pub fn receive_laser(&mut self, mj: f32) {
        self.ledger.receive(mj);
    }

    pub fn completion(&self, width: f32) -> f32 {
        match self.current.as_ref().and_then(shape).map(|s| s.mj) {
            None => 0.0,
            Some(mj) if self.ledger.stored >= mj => width,
            Some(mj) => self.ledger.stored / mj * width,
        }
    }

    pub fn tick(&mut self, slots: &Inventory) -> Option<Craft> {
        self.ledger.advance();
        if self.current.as_ref().is_some_and(|c| !can_make(slots, c)) {
            self.set_next(slots);
        }
        let output = self.current.clone()?;
        let done = shape(&output)?;
        if self.ledger.stored < done.mj {
            return None;
        }
        self.ledger.stored = 0.0;
        let takes = take_list(slots, &done);
        let product = done.product();
        let mut after = slots.clone();
        for &(i, n) in &takes {
            if let Some(Some(stack)) = after.slots.get_mut(i) {
                stack.count = stack.count.saturating_sub(n);
            }
        }
        self.set_next(&after);
        Some(Craft { takes, product })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Workbench {
    pub ledger: Ledger,
}

impl Workbench {

    pub fn needs_laser(&self, can_craft: bool) -> bool {
        can_craft && self.ledger.stored < CRAFT_MJ
    }

    pub fn receive_laser(&mut self, mj: f32) {
        self.ledger.receive(mj);
    }

    pub fn tick(&mut self, can_craft: bool) -> bool {
        self.ledger.advance();
        if can_craft && self.ledger.stored >= CRAFT_MJ {
            self.ledger.stored -= CRAFT_MJ;
            true
        } else {
            false
        }
    }
}
