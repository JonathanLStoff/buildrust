use rekkit_core::inventory::ItemStack;

pub const GRID: usize = 9;
pub const WIDTH: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum From {

    Grid,

    Neighbour { inventory: usize, slot: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Take {
    pub grid_slot: usize,
    pub from: From,
}

pub fn plan<D: Fn(&ItemStack) -> bool>(
    grid: &[Option<ItemStack>],
    neighbours: &[&[Option<ItemStack>]],
    leave_one: bool,
    damageable: D,
) -> Option<Vec<Take>> {

    let mut left: Vec<Vec<u32>> = neighbours
        .iter()
        .map(|inventory| {
            inventory
                .iter()
                .map(|stack| stack.as_ref().map_or(0, |s| s.count))
                .collect()
        })
        .collect();
    let keep = u32::from(leave_one);
    let mut takes = Vec::new();
    for (grid_slot, stack) in grid.iter().enumerate() {
        let wanted = match stack {
            Some(wanted) => wanted,
            None => continue,
        };
        if wanted.count > keep {
            takes.push(Take {
                grid_slot,
                from: From::Grid,
            });
            continue;
        }
        let (inventory, slot) = find(wanted, neighbours, &left, &damageable)?;
        left[inventory][slot] -= 1;
        takes.push(Take {
            grid_slot,
            from: From::Neighbour { inventory, slot },
        });
    }
    Some(takes)
}

fn find<D: Fn(&ItemStack) -> bool>(
    wanted: &ItemStack,
    neighbours: &[&[Option<ItemStack>]],
    left: &[Vec<u32>],
    damageable: &D,
) -> Option<(usize, usize)> {
    neighbours
        .iter()
        .enumerate()
        .find_map(|(inventory, slots)| {
            slots.iter().enumerate().find_map(|(slot, stack)| {
                let have = stack.as_ref()?;
                let same = have.item_id == wanted.item_id
                    && (damageable(have) || have.damage == wanted.damage);
                (same && left[inventory][slot] > 0).then_some((inventory, slot))
            })
        })
}

pub fn leftover(container: Option<ItemStack>, max_damage: Option<u32>) -> Option<ItemStack> {
    let container = container?;
    match max_damage {
        Some(max) if u32::from(container.damage) >= max => None,
        _ => Some(container),
    }
}

pub fn crafts(do_remove: bool, result: Option<&ItemStack>) -> bool {
    do_remove && result.is_some()
}
