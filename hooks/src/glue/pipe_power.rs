use super::pipes::{At, pipe_at};
use super::{burst, mj};
use bc::Direction;
use bc::transport::connect::{Family, Material, Pipe};
use bc::transport::power::{Action, Around, PowerPipe, Receiver};
use bc::transport::power_wood::WoodPipe;
use mod_api::*;
use rekkit_hooks::model_box::block_box;
use rekkit_hooks::power::{MjConduit, MjReceiver};
use rekkit_hooks::{Entity, Game, machine, power};
use std::cell::RefCell;

const SHOWN: &str = "shown";
const OVERLOAD: i64 = 1 << 42;

const SHOW_EVERY: i64 = 20;

const BLAST: f32 = 3.0;

#[derive(Clone, Copy)]
pub enum Flow {
    Mj(f32),
    Ask(i32),
}

type Ticking = ((DimensionKey, [i32; 3]), Vec<(Direction, Flow)>);

thread_local! {
    static TICKING: RefCell<Option<Ticking>> = const { RefCell::new(None) };
}

struct Beside {
    pipes: [bool; 6],
    conduits: [Option<Capability<dyn MjConduit>>; 6],
    machines: [Option<(Capability<dyn MjReceiver>, Receiver)>; 6],
}

impl Around for Beside {
    fn pipe(&self, side: Direction) -> bool {
        self.pipes[side as usize]
    }

    fn receiver(&self, side: Direction) -> Option<Receiver> {
        self.machines[side as usize].as_ref().map(|(_, ask)| *ask)
    }
}

fn look(game: &mut Game, at: &At) -> Beside {
    let mut beside = Beside {
        pipes: [false; 6],
        conduits: Default::default(),
        machines: Default::default(),
    };
    for side in Direction::ALL.into_iter().filter(|&side| at.joins(side)) {
        let to = at.beside(side);
        if pipe_at(game, to).is_some_and(|pipe| pipe.family == Family::Power) {
            beside.pipes[side as usize] = true;
        } else if let Some(conduit) = power::conduit(game, at.pos, side) {
            beside.pipes[side as usize] = true;
            beside.conduits[side as usize] = Some(conduit);
        } else if let Some(machine) = power::receiver(game, at.pos, side) {
            let engine = game.native_block(to).starts_with("buildrust:engine_");
            let max = machine.store(game.host).max_in;
            let ask = if engine { 0 } else { max as i32 };
            beside.machines[side as usize] = Some((machine, Receiver { ask, takes: true }));
        }
    }
    beside
}

fn put(nbt: &mut Compound, pipe: Pipe, now: i64, from: Direction, flow: Flow) -> bool {
    let change = |state: &mut PowerPipe| match flow {
        Flow::Mj(mj) => state.receive(now, from, mj),
        Flow::Ask(mj) => {
            state.request(now, from, mj);
            false
        }
    };
    if pipe.material == Material::Wood {
        let mut wood = machine::load(nbt).unwrap_or_else(|| WoodPipe::new(now));
        let full = change(&mut wood.pipe);
        machine::store(nbt, &wood);
        full
    } else {
        let mut state = machine::load(nbt).unwrap_or_else(|| PowerPipe::new(pipe.material, now));
        let full = change(&mut state);
        machine::store(nbt, &state);
        full
    }
}

fn power_pipe(game: &Game, pos: [i32; 3]) -> Option<Pipe> {
    pipe_at(game, pos).filter(|pipe| pipe.family == Family::Power)
}

pub fn pass(game: &mut Game, pos: [i32; 3], from: Direction, flow: Flow) {
    let Some(pipe) = power_pipe(game, pos) else {
        return;
    };
    let here = (game.level.dimension(), pos);
    let held = TICKING.with_borrow_mut(|ticking| match ticking {
        Some((at, late)) if *at == here => {
            late.push((from, flow));
            true
        }
        _ => false,
    });
    if held {
        return;
    }
    let now = game.game_time();
    let full = game
        .native_with_mod_block_entity(pos, |entity| put(&mut entity.nbt, pipe, now, from, flow));
    if full == Some(true) {
        explode(game, pos);
    }
}

pub fn asked(game: &mut Game, pos: [i32; 3], from: Direction) -> Option<i32> {
    let pipe = power_pipe(game, pos)?;
    let nbt = game.host.block_entity(game.level, pos)?.data(&*game.host)?;
    let state: PowerPipe = if pipe.material == Material::Wood {
        machine::load::<WoodPipe>(&nbt)?.pipe
    } else {
        machine::load(&nbt)?
    };
    let query = if state.at == game.game_time() {
        state.query_now
    } else {
        state.query_next
    };
    Some(query.iter().sum::<i32>() - query[from as usize])
}

pub fn tick(game: &mut Game, at: &At, entity: &mut Entity) {
    let now = game.game_time();
    let beside = look(game, at);
    let (done, pipe) = if at.pipe.material == Material::Wood {
        let mut wood = machine::load(&entity.nbt).unwrap_or_else(|| WoodPipe::new(now));
        wood.store = mj::load(&entity.nbt);
        let done = wood.tick(now, &beside);
        mj::store(&mut entity.nbt, &wood.store);
        mj::shut(&mut entity.nbt, !wood.takes());
        machine::store(&mut entity.nbt, &wood);
        (done, wood.pipe)
    } else {
        let state = machine::load(&entity.nbt);
        let mut state = state.unwrap_or_else(|| PowerPipe::new(at.pipe.material, now));
        let done = state.tick(now, &beside);
        if state.is_idle() {
            entity.nbt.remove(&"state".into());
        } else {
            machine::store(&mut entity.nbt, &state);
        }
        (done, state)
    };
    show(game, at.pos, entity, &pipe, now);
    let here = (game.level.dimension(), at.pos);
    TICKING.set(Some((here, Vec::new())));
    for action in done {
        match action {
            Action::ToPipe { side, mj } => {
                if let Some(conduit) = &beside.conduits[side as usize] {
                    conduit.receive(game.host, mj.into());
                } else {
                    pass(game, at.beside(side), side.opposite(), Flow::Mj(mj));
                }
            }
            Action::ToMachine { side, mj } => {
                if let Some((machine, _)) = &beside.machines[side as usize] {
                    machine.receive(game.host, mj.into());
                }
            }
            Action::Request { side, mj } => {
                if let Some(conduit) = &beside.conduits[side as usize] {
                    conduit.request(game.host, mj);
                } else {
                    pass(game, at.beside(side), side.opposite(), Flow::Ask(mj));
                }
            }
            Action::Explode => explode(game, at.pos),
        }
    }
    let mut full = false;
    for (from, flow) in TICKING.take().map_or_else(Vec::new, |(_, late)| late) {
        full |= put(&mut entity.nbt, at.pipe, now, from, flow);
    }
    if full {
        explode(game, at.pos);
    }
}

fn explode(game: &mut Game, pos: [i32; 3]) {
    burst(game, pos, BLAST);
    game.set_block(pos, "minecraft:air");
}

fn show(game: &mut Game, pos: [i32; 3], entity: &mut Entity, pipe: &PowerPipe, now: i64) {
    let bars = pipe.display.iter().enumerate();
    let mut shown = bars.fold(0, |all, (i, &bar)| {
        all | i64::from(bar.clamp(0, 100)) << (7 * i)
    });
    if pipe.overload {
        shown |= OVERLOAD;
    }
    let turn = i64::from(pos[0] ^ pos[1] ^ pos[2]);
    let due = (now + turn).rem_euclid(SHOW_EVERY) == 0;
    if due && shown != read(&entity.nbt) {
        entity.nbt.insert(SHOWN.into(), Tag::Long(shown));
        game.sync(pos);
    }
}

fn read(nbt: &Compound) -> i64 {
    match nbt.get(&SHOWN.into()) {
        Some(Tag::Long(shown)) => *shown,
        _ => 0,
    }
}

pub fn flows(nbt: &Compound) -> bool {
    read(nbt) & !OVERLOAD != 0
}

pub fn sent(nbt: &Compound, sent: &mut Compound) {
    if let Some(shown) = nbt.get(&SHOWN.into()) {
        sent.insert(SHOWN.into(), shown.clone());
    }
}

pub fn draw(nbt: &Compound, draw: &mut dyn BlockEntityDrawContext) {
    let shown = read(nbt);
    let sprite = if shown & OVERLOAD != 0 {
        "buildrust:block/blocks_006"
    } else {
        "buildrust:block/blocks_004"
    };
    for side in Direction::ALL {
        let bar = shown >> (7 * side as i64) & 0x7F;
        if bar == 0 {
            continue;
        }

        let half = 0.0025 + 0.495 / 200.0 * bar.min(99) as f32;
        let out = side.offset();
        let low = out.map(|along| if along < 0 { 0.0 } else { 0.5 - half });
        let high = out.map(|along| if along > 0 { 1.0 } else { 0.5 + half });
        for (corners, uv) in block_box(low, high) {
            draw.quad(sprite, corners, uv, 0x00FF_FFFF);
        }
    }
}
