pub mod after;
pub mod auto_workbench;
pub mod beams;
pub mod blueprints;
mod bpt_blocks;
pub mod builders;
pub mod energy;
pub mod filler;
pub mod fluids;
pub mod frames;
pub mod ground;
pub mod ground_gen;
pub mod hopper;
pub mod kept;
pub mod laser;
pub mod markers;
pub mod mining_well;
pub mod mj;
pub mod pipe_filters;
pub mod pipe_gate;
pub mod pipe_items;
pub mod pipe_kit;
pub mod pipe_liquids;
pub mod pipe_power;
pub mod pipe_suck;
pub mod pipes;
pub mod quarry;
pub mod refinery;
pub mod tables;

use bc::Direction;
use mod_api::{
    BlockState, ExplosionInteraction, ExplosionSettings, LevelHost, Registrar,
    StateForPlacementEvent,
};
use rekkit_hooks::{Game, game};

pub fn register(r: &mut dyn Registrar) {
    let _ = game::DUST.set(r.particle_key("minecraft:dust"));
    energy::register(r);
    pipes::register(r);
    fluids::register(r);
    markers::register(r);
    frames::register(r);
    quarry::register(r);
    mining_well::register(r);
    hopper::register(r);
    refinery::register(r);
    tables::register(r);
    auto_workbench::register(r);
    filler::register(r);
    ground_gen::register(r);
    builders::register(r);
    blueprints::register(r);
    laser::register(r);
    pipe_filters::register(r);
    pipe_kit::register(r);
    pipe_gate::register(r);
}

pub fn facing(game: &Game, pos: [i32; 3]) -> Direction {
    let name = game.native_block_property(pos, "facing");
    name.and_then(|name| named(&name)).unwrap_or(Direction::Up)
}

pub fn named(name: &str) -> Option<Direction> {
    Direction::ALL.into_iter().find(|&d| label(d) == name)
}

pub fn turn_sideways(game: &mut Game, pos: [i32; 3]) {
    let to = match facing(game, pos) {
        Direction::West => Direction::South,
        Direction::South => Direction::East,
        Direction::East => Direction::North,
        _ => Direction::West,
    };
    game.native_set_block_property(pos, "facing", label(to));
}

pub const fn label(d: Direction) -> &'static str {
    match d {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

pub fn put_on(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    let toward = |side: &Direction| game::face(*side) == event.context.face;
    let side = label(Direction::ALL.into_iter().find(toward)?);
    let states = level.block_states();
    Some(event.state.with(&states, "facing", side).ok())
}

pub fn is_wrench(item: &str) -> bool {
    item == "buildrust:wrench"
}

pub fn is_pipe(item: &str) -> bool {
    bc::transport::connect::Pipe::from_id(item).is_some()
}

fn burst(game: &mut Game, pos: [i32; 3], range: f32) {
    let center = pos.map(f64::from);
    let blocks = ExplosionInteraction::Block;
    let settings = ExplosionSettings::default();
    let level = game.level;
    let blast = level.explode(game.host, None, center, range, false, blocks, settings);
    if let Err(error) = blast {
        log::error!("no explosion at {pos:?}: {error:?}");
    }
}
