use super::connect::Material;
use super::power::{Action, Around, PowerPipe};
use crate::power::{config, Config, Power};
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

pub const MAX_OVERHEAT_TICKS: i32 = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WoodPipe {

    #[serde(skip)]
    pub store: Power,

    pub overheat: i32,

    pub pipe: PowerPipe,
}

fn store_config() -> Config {
    config("buildrust:pipe_power_wood").expect("pipe_power_wood has a config")
}

pub fn push_for(stored: f32) -> f32 {
    if stored > 40.0 {
        stored / 40.0 + 4.0
    } else if stored > 10.0 {
        stored / 10.0
    } else {
        1.0
    }
}

impl WoodPipe {

    pub fn new(now: i64) -> Self {
        Self {
            store: Power::default(),
            overheat: 0,
            pipe: PowerPipe::new(Material::Wood, now),
        }
    }

    pub fn takes(&self) -> bool {
        self.overheat == 0
    }

    pub fn tick(&mut self, now: i64, around: &impl Around) -> Vec<Action> {
        let mut out = self.pipe.tick(now, around);
        if out.iter().any(|a| matches!(a, Action::Explode)) {
            return out;
        }

        let cfg = store_config();
        self.store.fade(&cfg, now);
        if self.store.stored >= cfg.capacity {
            if self.overheat < MAX_OVERHEAT_TICKS {
                self.overheat += 1;
            }
        } else if self.overheat > 0 {
            self.overheat -= 1;
        }

        for side in Direction::ALL {
            if around.pipe(side) {
                let mj = self.store.spend(1.0, push_for(self.store.stored));
                out.push(Action::ToPipe { side, mj });
            }
        }
        out
    }
}
