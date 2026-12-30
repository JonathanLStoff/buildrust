use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

pub const PULSE_SPEED: f32 = 0.1;

pub const SEND_AT: f32 = 0.5;

pub const PULSE_MJ: f32 = 1.0;

pub const PULSE_SIDE: Direction = Direction::West;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pulse {
    pub side: Direction,
    pub mj: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct EnergyPulser {

    pub progress: f32,

    pub part: u8,

    pub active: bool,
}

impl EnergyPulser {

    pub fn enable(&mut self) {
        self.active = true;
    }

    pub fn disable(&mut self) {
        self.active = false;
    }

    pub fn update(&mut self, has_store: bool) -> Option<Pulse> {
        if !has_store {
            return None;
        }
        if self.part == 0 {
            if self.active {
                self.part = 1;
            }
            return None;
        }
        self.progress += PULSE_SPEED;
        if self.progress > SEND_AT && self.part == 1 {
            self.part = 2;
            return Some(Pulse {
                side: PULSE_SIDE,
                mj: PULSE_MJ,
            });
        }

        if self.progress >= 1.0 {
            self.progress = 0.0;
            self.part = 0;
        }
        None
    }
}
