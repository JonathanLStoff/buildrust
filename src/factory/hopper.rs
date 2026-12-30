use rekkit_core::inventory::ItemStack;

pub const SLOTS: usize = 4;

pub const STACK_SIZE: u32 = 64;

pub const PERIOD: u64 = 5;

pub fn pick(
    slots: &[Option<ItemStack>],
    time: u64,
    accepts: impl Fn(&ItemStack) -> bool,
) -> Option<usize> {
    if !time.is_multiple_of(PERIOD) {
        return None;
    }
    slots.iter().enumerate().find_map(|(slot, stack)| {
        let stack = stack.as_ref()?;

        accepts(&ItemStack {
            count: 1,
            ..stack.clone()
        })
        .then_some(slot)
    })
}
