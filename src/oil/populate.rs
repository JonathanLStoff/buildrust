use rekkit_core::grid::BlockPos;
use std::collections::BTreeMap;

pub const TOP: i32 = 319;
const OIL: &str = "buildrust:oil";
const AIR: &str = "minecraft:air";

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub at: BlockPos,
    pub block: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Air,

    Bedrock,

    Sand,

    OilStill,

    OilMoving,

    Water,

    Pass,

    Soft,

    Bore,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Biome {

    Desert,
    Hell,
    Sky,
    Other,
}

impl Biome {

    pub fn left_out(self) -> bool {
        matches!(self, Biome::Hell | Biome::Sky)
    }
}

pub trait Terrain {

    fn bottom(&self) -> i32;

    fn kind_at(&self, pos: BlockPos) -> Kind;

    fn biome_at(&self, x: i32, z: i32) -> Biome;
}

pub trait Rolls {

    fn next_int(&mut self, n: i32) -> i32;

    fn next_float(&mut self) -> f32;

    fn next_double(&mut self) -> f64;
}

struct Ground<'a, T: Terrain, R: Rolls> {
    terrain: &'a T,
    rolls: &'a mut R,
    written: BTreeMap<BlockPos, Kind>,
    places: Vec<Place>,
}

impl<'a, T: Terrain, R: Rolls> Ground<'a, T, R> {
    fn new(terrain: &'a T, rolls: &'a mut R) -> Self {
        Self {
            terrain,
            rolls,
            written: BTreeMap::new(),
            places: Vec::new(),
        }
    }

    fn kind(&self, x: i32, y: i32, z: i32) -> Kind {
        let at = BlockPos::new(x, y, z);
        self.written
            .get(&at)
            .copied()
            .unwrap_or_else(|| self.terrain.kind_at(at))
    }

    fn is_oil(&self, x: i32, y: i32, z: i32) -> bool {
        matches!(self.kind(x, y, z), Kind::OilStill | Kind::OilMoving)
    }

    fn write(&mut self, x: i32, y: i32, z: i32, kind: Kind, block: &'static str) {
        let at = BlockPos::new(x, y, z);
        self.written.insert(at, kind);
        self.places.push(Place { at, block });
    }

    fn oil(&mut self, x: i32, y: i32, z: i32) {
        self.write(x, y, z, Kind::OilStill, OIL);
    }

    fn air(&mut self, x: i32, y: i32, z: i32) {
        self.write(x, y, z, Kind::Air, AIR);
    }

    fn populate(&mut self, x: i32, z: i32, biome: Biome) {

        if biome == Biome::Desert && self.rolls.next_float() > 0.97 {
            let start_x = self.rolls.next_int(10) + 2;
            let start_z = self.rolls.next_int(10) + 2;
            let (i, k) = (start_x + x, start_z + z);

            for j in (66..=TOP).rev() {
                if self.kind(i, j, k) != Kind::Air {
                    if self.kind(i, j, k) == Kind::Sand {
                        self.surface_deposit(i, j, k, 3);
                    }
                    break;
                }
            }
        }

        let medium = self.rolls.next_double() <= 0.0015;
        let large = self.rolls.next_double() <= 5.0E-5;
        if !medium && !large {
            return;
        }
        let cx = x;

        let cy = 20 + self.rolls.next_int(10);
        let cz = z;

        let r = if large {
            8 + self.rolls.next_int(9)
        } else {
            4 + self.rolls.next_int(4)
        };
        self.sphere(cx, cy, cz, r);
        self.column(cx, cy, cz, large);
    }

    fn sphere(&mut self, cx: i32, cy: i32, cz: i32, r: i32) {
        let r2 = r * r;
        for bx in -r..=r {
            for by in -r..=r {
                for bz in -r..=r {
                    if bx * bx + by * by + bz * bz <= r2 {
                        self.oil(bx + cx, by + cy, bz + cz);
                    }
                }
            }
        }
    }

    fn column(&mut self, cx: i32, cy: i32, cz: i32, large: bool) {
        let mut started = false;
        for y in (cy..=TOP).rev() {
            let kind = self.kind(cx, y, cz);
            if !started && !matches!(kind, Kind::Air | Kind::Pass | Kind::Soft) {
                started = true;

                let radius = if large {
                    20 + self.rolls.next_int(20)
                } else {
                    5 + self.rolls.next_int(5)
                };
                self.surface_deposit(cx, y, cz, radius);

                let top = if large {
                    (y + 30).min(TOP)
                } else {
                    (y + 4).min(TOP)
                };
                for h in y + 1..=top {
                    self.oil(cx, h, cz);
                }
            } else if started {
                self.oil(cx, y, cz);
            }
        }
    }

    fn surface_deposit(&mut self, x: i32, y: i32, z: i32, radius: i32) {
        self.set_oil_with_proba(1.0, x, y, z, true);

        for w in 1..=radius {

            let proba = (radius - w + 4) as f32 / (radius + 4) as f32;
            for d in -w..=w {
                self.set_oil_with_proba(proba, x + d, y, z + w, false);
                self.set_oil_with_proba(proba, x + d, y, z - w, false);
                self.set_oil_with_proba(proba, x + w, y, z + d, false);
                self.set_oil_with_proba(proba, x - w, y, z + d, false);
            }
        }

        for dx in x - radius..=x + radius {
            for dz in z - radius..=z + radius {
                if self.kind(dx, y - 1, dz) != Kind::OilStill
                    && self.is_oil(dx + 1, y - 1, dz)
                    && self.is_oil(dx - 1, y - 1, dz)
                    && self.is_oil(dx, y - 1, dz + 1)
                    && self.is_oil(dx, y - 1, dz - 1)
                {
                    self.set_oil_with_proba(1.0, dx, y, dz, true);
                }
            }
        }
    }

    fn set_oil_with_proba(&mut self, proba: f32, x: i32, y: i32, z: i32, force: bool) {
        let roll = self.rolls.next_float();
        let supported = roll <= proba && self.kind(x, y - 2, z) != Kind::Air;
        if !supported && !force {
            return;
        }
        let adjacent = (-1..=1).any(|d| {
            self.is_oil(x + d, y - 1, z)
                || self.is_oil(x - d, y - 1, z)
                || self.is_oil(x, y - 1, z + d)
                || self.is_oil(x, y - 1, z - d)
        });
        if !adjacent && !force {
            return;
        }

        if matches!(
            self.kind(x, y, z),
            Kind::Water | Kind::OilStill | Kind::OilMoving
        ) {
            self.oil(x, y, z);
        } else {
            self.air(x, y, z);
        }
        self.oil(x, y - 1, z);
    }
}

pub fn oil<T: Terrain, R: Rolls>(
    terrain: &T,
    rolls: &mut R,
    chunk_x: i32,
    chunk_z: i32,
) -> Vec<Place> {

    let biome = terrain.biome_at(chunk_x + 16, chunk_z + 16);
    let mut ground = Ground::new(terrain, rolls);
    if !biome.left_out() {
        ground.populate(chunk_x, chunk_z, biome);
    }
    ground.places
}
