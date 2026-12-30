use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look<'a> {

    pub id: &'a str,

    pub full_cube: bool,

    pub tile_entity: bool,

    pub has_item: bool,
}

fn excluded(id: &str) -> bool {
    matches!(id, "minecraft:bedrock" | "minecraft:sponge") || id.ends_with("leaves")
}

pub fn is_facade(look: &Look<'_>) -> bool {

    if look.id == "minecraft:glass" {
        return true;
    }
    look.full_cube && !look.tile_entity && look.has_item && !excluded(look.id)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facades {
    sides: [Option<String>; 6],
}

impl Facades {

    #[allow(clippy::result_unit_err)]
    pub fn add(&mut self, side: Direction, block: &str) -> Result<Option<String>, ()> {
        let slot = &mut self.sides[side as usize];
        if slot.as_deref() == Some(block) {
            return Err(());
        }
        Ok(slot.replace(block.to_string()))
    }

    pub fn remove(&mut self, side: Direction) -> Option<String> {
        self.sides[side as usize].take()
    }

    pub fn block(&self, side: Direction) -> Option<&str> {
        self.sides[side as usize].as_deref()
    }

    pub fn drops(&self) -> Vec<String> {
        self.sides.iter().flatten().cloned().collect()
    }
}

const THICKNESS: f32 = 0.0625;

const HOLE_LO: f32 = 0.25;
const HOLE_HI: f32 = 0.75;

fn axis(side: Direction) -> (usize, bool) {
    match side {
        Direction::Down => (1, false),
        Direction::Up => (1, true),
        Direction::North => (2, false),
        Direction::South => (2, true),
        Direction::West => (0, false),
        Direction::East => (0, true),
    }
}

fn cut(mut b: [f32; 6], axis: usize, lo: f32, hi: f32) -> [f32; 6] {
    b[axis] = lo;
    b[axis + 3] = hi;
    b
}

pub fn plate(side: Direction) -> [f32; 6] {
    let (n, far) = axis(side);
    let b = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    if far {
        cut(b, n, 1.0 - THICKNESS, 1.0)
    } else {
        cut(b, n, 0.0, THICKNESS)
    }
}

pub fn pieces(side: Direction, joined: bool) -> Vec<[f32; 6]> {
    let p = plate(side);
    if !joined {
        let (n, far) = axis(side);
        let stub = if far {
            cut(
                [HOLE_LO, HOLE_LO, HOLE_LO, HOLE_HI, HOLE_HI, HOLE_HI],
                n,
                HOLE_HI,
                1.0 - THICKNESS,
            )
        } else {
            cut(
                [HOLE_LO, HOLE_LO, HOLE_LO, HOLE_HI, HOLE_HI, HOLE_HI],
                n,
                THICKNESS,
                HOLE_LO,
            )
        };
        return vec![p, stub];
    }
    let (n, _) = axis(side);
    let (u, v) = match n {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let mid = cut(p, u, HOLE_LO, HOLE_HI);
    vec![
        cut(p, u, 0.0, HOLE_LO),
        cut(p, u, HOLE_HI, 1.0),
        cut(mid, v, 0.0, HOLE_LO),
        cut(mid, v, HOLE_HI, 1.0),
    ]
}
