use rekkit_core::grid::BlockPos;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

const DEFAULT_SPAN: [i32; 3] = [10, 4, 10];

const MIN_SPAN: i32 = 3;

const MIN_HEIGHT: i32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    pub min: BlockPos,
    pub max: BlockPos,
}

impl Area {

    pub fn default_behind(quarry: BlockPos, facing: Direction) -> Self {
        let BlockPos(l, m, n) = quarry;
        let (x, z) = match facing.opposite() {

            Direction::East => (l + 1, n - 5),

            Direction::West => (l - 11, n - 5),

            Direction::South => (l - 5, n + 1),

            _ => (l - 5, n - 11),
        };
        Self {
            min: BlockPos::new(x, m, z),
            max: BlockPos::new(
                x + DEFAULT_SPAN[0],
                m + DEFAULT_SPAN[1],
                z + DEFAULT_SPAN[2],
            ),
        }
    }

    pub fn from_marks(a: BlockPos, b: BlockPos, chunk_depth: i32) -> Option<Self> {
        let min = BlockPos::new(a.0.min(b.0), a.1.min(b.1), a.2.min(b.2));
        let max = BlockPos::new(a.0.max(b.0), a.1.max(b.1), a.2.max(b.2));
        let (sx, sy, sz) = Self { min, max }.size();
        if sx < MIN_SPAN
            || sz < MIN_SPAN
            || (i64::from(sx) * i64::from(sz)) >> 8 >= i64::from(chunk_depth)
        {
            return None;
        }

        let top = min.1 + sy.max(MIN_HEIGHT) - 1;
        Some(Self {
            min,
            max: BlockPos::new(max.0, top, max.2),
        })
    }

    pub fn size(&self) -> (i32, i32, i32) {
        (
            self.max.0 - self.min.0 + 1,
            self.max.1 - self.min.1 + 1,
            self.max.2 - self.min.2 + 1,
        )
    }

    pub fn cells(&self, origin_y: i32) -> Vec<BlockPos> {
        let top = origin_y + self.size().1;
        (origin_y..top).rev().flat_map(|y| self.layer(y)).collect()
    }

    pub fn frame(&self, origin_y: i32) -> Vec<BlockPos> {
        let last = origin_y + self.size().1 - 1;
        (origin_y..=last)
            .flat_map(|y| self.layer(y))
            .filter(|at| {
                let x = at.0 == self.min.0 || at.0 == self.max.0;
                let z = at.2 == self.min.2 || at.2 == self.max.2;
                x && z || (x || z) && (at.1 == origin_y || at.1 == last)
            })
            .collect()
    }

    fn layer(&self, y: i32) -> impl Iterator<Item = BlockPos> {
        let (min, max) = (self.min, self.max);
        (min.0..=max.0).flat_map(move |x| (min.2..=max.2).map(move |z| BlockPos::new(x, y, z)))
    }
}
