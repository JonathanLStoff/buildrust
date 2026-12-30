use rekkit_core::side::Direction;

pub const DECAYING: u8 = 1;

pub const ROLLS: u32 = 10;

pub fn decays(meta: u8, roll: u32) -> bool {
    meta == DECAYING && roll > 5
}

pub fn bounds(linked: impl Fn(Direction) -> bool) -> [f64; 6] {
    let min = |side: Direction| if linked(side) { 0.0 } else { 0.25 };
    let max = |side: Direction| if linked(side) { 1.0 } else { 0.75 };
    [
        min(Direction::West),
        min(Direction::Down),
        min(Direction::North),
        max(Direction::East),
        max(Direction::Up),
        max(Direction::South),
    ]
}
