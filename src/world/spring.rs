use crate::oil::populate::{Kind, Place, Rolls, Terrain, TOP};
use rekkit_core::grid::BlockPos;

const SPRING: &str = "buildrust:eternal_spring";
const WATER: &str = "minecraft:water";

pub fn spring<T: Terrain, R: Rolls>(
    terrain: &T,
    rolls: &mut R,
    chunk_x: i32,
    chunk_z: i32,
) -> Vec<Place> {

    if terrain.biome_at(chunk_x, chunk_z).left_out() {
        return Vec::new();
    }
    let x = chunk_x + rolls.next_int(16);
    let z = chunk_z + rolls.next_int(16);
    let bottom = terrain.bottom();
    let at = |y: i32| BlockPos::new(x, y, z);

    for i in bottom..bottom + 5 {
        if terrain.kind_at(at(i)) != Kind::Bedrock {
            continue;
        }
        let mut places = vec![Place {
            at: at(i + 1),
            block: SPRING,
        }];

        for j in i + 2..TOP - 10 {
            let here = at(j);
            if bored(terrain, here) {
                places.push(Place {
                    at: here,
                    block: WATER,
                });
            } else {

                if terrain.kind_at(here) == Kind::Air {
                    places.push(Place {
                        at: here,
                        block: WATER,
                    });
                }
                break;
            }
        }
        return places;
    }
    Vec::new()
}

fn bored<T: Terrain>(terrain: &T, at: BlockPos) -> bool {
    matches!(terrain.kind_at(at), Kind::Bore | Kind::Soft)
}
