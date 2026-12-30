use super::items::NORMAL_SPEED;
use crate::power::Power;
use rekkit_core::side::Direction;

pub const REACH: i32 = 4;

pub const IDLE_MJ: f32 = 1.0;

pub const REMEMBERED: usize = 32;

pub fn mouth(joined: u8) -> Option<Direction> {
    let mut sides = Direction::ALL
        .into_iter()
        .filter(|side| joined & side.bit() != 0);
    let only = sides.next()?;
    sides.next().is_none().then(|| only.opposite())
}

pub fn area(mouth: Direction, distance: i32) -> ([i32; 3], [i32; 3]) {
    let out = mouth.offset();
    let near = out.map(|along| if along > 0 { distance } else { -distance });
    let far = out.map(|along| match along {
        0 => distance + 1,
        1 => distance + 1,
        _ => 1 - distance,
    });
    (near, far)
}

pub fn can(power: &Power, distance: i32) -> bool {
    power.would_spend(1.0, distance as f32) >= distance as f32
}

pub fn take(power: &mut Power, count: u32, distance: i32) -> u32 {
    if distance == 0 {
        return count;
    }
    let distance = distance as f32;
    let used = power.spend(distance, count as f32 * distance);
    ((used / distance) as u32).min(count)
}

pub fn speed(motion: [f64; 3]) -> f32 {
    let speed = motion.iter().map(|along| along * along).sum::<f64>().sqrt();
    ((speed / 2.0 - 0.05) as f32).max(NORMAL_SPEED)
}
