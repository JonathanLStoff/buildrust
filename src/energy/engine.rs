use crate::power::{Config, Power};
use rekkit_core::fluid::{FluidStack, FluidTank};
use serde::{Deserialize, Serialize};

pub const TANK_MB: u32 = 10_000;
pub const MAX_HEAT: i32 = 100_000;

pub const COOLANT_THRESHOLD: i32 = 49_000;

const PENALTY: i32 = 600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Wood,
    Stone,
    Iron,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Blue,
    Green,
    Yellow,
    Red,
    Explosion,
}

impl Kind {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "buildrust:engine_wood" => Some(Self::Wood),
            "buildrust:engine_stone" => Some(Self::Stone),
            "buildrust:engine_iron" => Some(Self::Iron),
            _ => None,
        }
    }

    pub const fn config(self) -> Config {
        match self {
            Self::Wood => Config::new(1.0, 50.0, 1.0, 1_000.0),
            Self::Stone => Config::new(2.0, 200.0, 1.0, 10_000.0),
            Self::Iron => Config::new(2.0, 2_000.0, 1.0, 100_000.0),
        }
    }

    const fn max_out(self) -> f32 {
        match self {
            Self::Wood => 1.0,
            Self::Stone => 100.0,
            Self::Iron => 500.0,
        }
    }

    pub const fn explosion_range(self) -> f32 {
        match self {
            Self::Wood => 1.0,
            Self::Stone => 4.0,
            Self::Iron => 8.0,
        }
    }

    pub const fn piston_speed(self, stage: Stage) -> f32 {
        let speeds = match self {
            Self::Wood => [0.01, 0.02, 0.04, 0.08],
            Self::Stone => [0.02, 0.04, 0.08, 0.16],
            Self::Iron => [0.04, 0.05, 0.06, 0.07],
        };
        match stage {
            Stage::Blue => speeds[0],
            Stage::Green => speeds[1],
            Stage::Yellow => speeds[2],
            Stage::Red => speeds[3],
            Stage::Explosion => 0.0,
        }
    }
}

pub fn fuel(fluid: &str) -> Option<(f32, i32)> {
    match fluid {
        "minecraft:lava" => Some((1.0, 20)),
        "buildrust:oil" => Some((3.0, 20)),
        "buildrust:fuel" => Some((6.0, 100)),
        _ => None,
    }
}

pub fn coolant(fluid: &str) -> Option<f32> {
    (fluid == "minecraft:water").then_some(1.0)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stroke {
    #[default]
    Rest,
    Out,

    Back,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Engine {
    pub kind: Kind,
    pub energy: f32,

    #[serde(skip)]
    pub power: Power,
    pub progress: f32,
    pub stroke: Stroke,

    pub active: bool,
    pub burn_time: i32,
    pub total_burn_time: i32,

    pub output: f32,
    pub heat: i32,
    pub penalty: i32,
    was_lit: bool,

    burning: Option<String>,
    #[serde(skip, default = "tank")]
    pub fuel: FluidTank,
    #[serde(skip, default = "tank")]
    pub coolant: FluidTank,

    pub shown: Shown,
}

fn tank() -> FluidTank {
    FluidTank::new(TANK_MB)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Shown {
    pub since: i64,
    pub progress: f32,

    pub speed: f32,
}

impl Shown {

    pub fn at(&self, now: f64) -> f32 {
        let age = (now - self.since as f64).max(0.0) as f32;
        let progress = self.progress + age * self.speed;
        if progress < 1.0 || self.speed <= 0.0 {
            return progress.min(1.0);
        }

        let end = ((1.0 - self.progress) / self.speed).ceil();
        let whole = (1.0 / self.speed).ceil() + 1.0;
        ((age - end) % whole - 1.0).max(0.0) * self.speed
    }
}

pub fn lift(progress: f32) -> f32 {
    let part = if progress > 0.5 {
        1.0 - progress
    } else {
        progress
    };
    part * 2.0 * 7.99
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Around {
    pub now: i64,

    pub lit: bool,

    pub receiver: Option<(f32, f32)>,

    pub item_burn_time: i32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Done {

    pub push: f32,

    pub ate: bool,
    pub explode: bool,

    pub show: bool,
}

pub fn in_container(item: &str, hot: bool) -> Option<FluidStack> {
    let fluid = match item {
        "minecraft:water_bucket" => "minecraft:water",

        "minecraft:ice" if hot => "minecraft:water",
        "minecraft:lava_bucket" => "minecraft:lava",
        "buildrust:bucket_oil" => "buildrust:oil",
        "buildrust:bucket_fuel" => "buildrust:fuel",
        _ => return None,
    };
    Some(FluidStack::new(fluid, 1_000))
}

impl Stage {

    pub const fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Red | Self::Explosion => "red",
        }
    }
}

impl Engine {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            energy: 0.0,
            power: Power::default(),
            progress: 0.0,
            stroke: Stroke::Rest,
            active: false,
            burn_time: 0,
            total_burn_time: 0,
            output: 0.0,
            heat: 0,
            penalty: 0,
            was_lit: false,
            burning: None,
            fuel: tank(),
            coolant: tank(),
            shown: Shown::default(),
        }
    }

    pub fn stage(&self) -> Stage {
        let (value, max) = match self.kind {
            Kind::Iron => (self.heat as f32, MAX_HEAT as f32),
            _ => (self.energy, self.kind.config().capacity),
        };
        match value / max {
            part if part <= 0.25 => Stage::Blue,
            part if part <= 0.5 => Stage::Green,
            part if part <= 0.75 => Stage::Yellow,
            part if part <= 1.0 => Stage::Red,
            _ => Stage::Explosion,
        }
    }

    pub fn is_burning(&self, lit: bool) -> bool {
        match self.kind {
            Kind::Wood => lit,
            Kind::Stone => self.burn_time > 0,
            Kind::Iron => lit && self.penalty == 0 && self.fuel.amount_mb() > 0,
        }
    }

    pub fn tick(&mut self, around: &Around) -> Done {
        let mut done = Done::default();
        let config = self.kind.config();
        if self.power.works(&config) {
            let taken = self.power.spend(1.0, config.max_in);
            done.explode |= self.add(taken * 0.95);
        }
        self.power.fade(&config, around.now);

        if !around.lit {
            self.energy = (self.energy - 1.0).max(0.0);
        }
        match self.kind {

            Kind::Wood if around.lit && around.now % 20 == 0 => self.energy += 1.0,
            Kind::Iron => self.cool(around.lit),
            _ => {}
        }

        self.beat(around, &mut done);

        match self.kind {
            Kind::Wood => {}
            Kind::Stone => self.burn_item(around, &mut done),
            Kind::Iron => self.burn_fluid(around.lit, &mut done),
        }
        done.show = self.show(around.now);
        done
    }

    fn show(&mut self, now: i64) -> bool {
        let moving = self.active || self.stroke != Stroke::Rest;
        let speed = if moving {
            self.kind.piston_speed(self.stage())
        } else {
            0.0
        };
        let same = self.shown.speed == speed
            && (self.shown.at(now as f64) - self.progress).abs() <= speed * 1.5;
        if !same {
            self.shown = Shown {
                since: now,
                progress: self.progress,
                speed,
            };
        }
        !same
    }

    fn add(&mut self, mj: f32) -> bool {
        self.energy += mj;
        let explode = self.stage() == Stage::Explosion;
        self.energy = self.energy.min(self.kind.config().capacity);
        explode
    }

    fn available(&self, (min, max): (f32, f32)) -> f32 {
        let max = max.min(self.kind.max_out());
        if self.energy < min || max < min {
            0.0
        } else {
            self.energy.min(max)
        }
    }

    fn beat(&mut self, around: &Around, done: &mut Done) {
        if self.stroke == Stroke::Rest {
            self.active = around.lit
                && self.penalty <= 0
                && around.receiver.is_some_and(|r| self.available(r) > 0.0);
            if self.active {
                self.stroke = Stroke::Out;
            }
            return;
        }
        self.progress += self.kind.piston_speed(self.stage());
        if self.progress > 0.5 && self.stroke == Stroke::Out {
            self.stroke = Stroke::Back;
            if let Some(receiver) = around.receiver {
                done.push = self.available(receiver);
                self.energy -= done.push;
            }
        } else if self.progress >= 1.0 {
            self.progress = 0.0;
            self.stroke = Stroke::Rest;
        }
    }

    fn burn_item(&mut self, around: &Around, done: &mut Done) {
        self.output = 0.0;
        if self.burn_time > 0 {
            self.burn_time -= 1;
            self.output = 1.0;
            done.explode |= self.add(1.0);
        }
        if self.burn_time == 0 && around.lit {
            self.burn_time = around.item_burn_time;
            self.total_burn_time = around.item_burn_time;
            done.ate = self.burn_time > 0;
        }
    }

    fn burn_fluid(&mut self, lit: bool, done: &mut Done) {
        self.output = 0.0;
        if self.burning.is_none() {
            self.burning = self.fuel.fluid_id().map(String::from);
        }
        let Some((mj, ticks_per_mb)) = self.burning.as_deref().and_then(fuel) else {
            self.burning = None;
            return;
        };
        if self.penalty > 0 {
            return;
        }
        if !lit {
            if self.was_lit {
                self.was_lit = false;
                self.penalty = PENALTY;
            }
            return;
        }
        self.was_lit = true;
        self.burn_time = (self.burn_time - 1).max(0);
        if self.burn_time == 0 {
            if self.fuel.drain(1, true).is_none() {
                self.burning = None;
                return;
            }
            self.burn_time = ticks_per_mb;
        }
        self.output = mj;
        done.explode |= self.add(mj);
        self.heat += mj as i32;
    }

    fn cool(&mut self, lit: bool) {
        let extra = self.heat - COOLANT_THRESHOLD;
        if let Some(per_mb) = self.coolant.fluid_id().and_then(coolant) {
            if extra > 0 {
                let mb = (extra as f32 / per_mb).round() as u32;
                let used = self.coolant.drain(mb, true).map_or(0, |f| f.amount_mb);
                self.heat -= (used as f32 * per_mb) as i32;
            }
        }
        if self.penalty > 0 || !lit {
            self.heat = (self.heat - 10).max(0);
        }
        if self.heat == 0 && self.penalty > 0 {
            self.penalty -= 1;
        }
    }

    pub fn fill(&mut self, fluid: FluidStack, really: bool) -> u32 {
        if self.kind != Kind::Iron {
            0
        } else if coolant(&fluid.fluid_id).is_some() {
            self.coolant.fill(fluid, really)
        } else if fuel(&fluid.fluid_id).is_some() {
            self.fuel.fill(fluid, really)
        } else {
            0
        }
    }
}
