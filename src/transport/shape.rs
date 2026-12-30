use rekkit_core::side::Direction;

const CENTRE: [f32; 6] = [4.0, 4.0, 4.0, 12.0, 12.0, 12.0];

pub fn boxes(joined: u8) -> Vec<[f32; 6]> {
    let mut out = vec![CENTRE];
    for (bit, side) in Direction::ALL.into_iter().enumerate() {
        if (joined & (1 << bit)) != 0 {
            out.push(arm(side));
        }
    }
    out
}

fn arm(side: Direction) -> [f32; 6] {
    match side {
        Direction::Down => [4.0, 0.0, 4.0, 12.0, 4.0, 12.0],
        Direction::Up => [4.0, 12.0, 4.0, 12.0, 16.0, 12.0],
        Direction::North => [4.0, 4.0, 0.0, 12.0, 12.0, 4.0],
        Direction::South => [4.0, 4.0, 12.0, 12.0, 12.0, 16.0],
        Direction::West => [0.0, 4.0, 4.0, 4.0, 12.0, 12.0],
        Direction::East => [12.0, 4.0, 4.0, 16.0, 12.0, 12.0],
    }
}

pub fn facade(side: Direction) -> [f32; 6] {
    match side {
        Direction::Down => [0.0, 0.0, 0.0, 16.0, 1.0, 16.0],
        Direction::Up => [0.0, 15.0, 0.0, 16.0, 16.0, 16.0],
        Direction::North => [0.0, 0.0, 0.0, 16.0, 16.0, 1.0],
        Direction::South => [0.0, 0.0, 15.0, 16.0, 16.0, 16.0],
        Direction::West => [0.0, 0.0, 0.0, 1.0, 16.0, 16.0],
        Direction::East => [15.0, 0.0, 0.0, 16.0, 16.0, 16.0],
    }
}
