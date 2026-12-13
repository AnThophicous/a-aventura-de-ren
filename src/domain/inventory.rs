use super::items::Item;

pub const SLOTS: usize = 10;
pub const HOTBAR: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stack {
    pub item: Item,
    pub count: u16,
}

pub struct Inventory {
    slots: [Option<Stack>; SLOTS],
    selected: usize,
}

impl Inventory {
    pub fn starting() -> Inventory {
        let mut inventory = Inventory {
            slots: [None; SLOTS],
            selected: 0,
        };
        for (item, count) in [
            (Item::Axe, 1),
            (Item::Hoe, 1),
            (Item::WateringCan, 1),
            (Item::Bread, 3),
            (Item::Shovel, 1),
            (Item::WheatSeeds, 10),
            (Item::CornSeeds, 6),
        ] {
            inventory.add(item, count);
        }
        inventory
    }

    pub fn restore(slots: [Option<Stack>; SLOTS], selected: usize) -> Inventory {
        Inventory {
            slots,
            selected: selected.min(HOTBAR - 1),
        }
    }

    pub fn slots(&self) -> [Option<Stack>; SLOTS] {
        self.slots
    }

    pub fn slot(&self, index: usize) -> Option<Stack> {
        self.slots[index]
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn held(&self) -> Option<Item> {
        self.slots[self.selected].map(|stack| stack.item)
    }

    pub fn select(&mut self, index: usize) {
        self.selected = index.min(HOTBAR - 1);
    }

    pub fn select_next(&mut self, step: isize) {
        self.selected = (self.selected as isize + step).rem_euclid(HOTBAR as isize) as usize;
    }

    pub fn add(&mut self, item: Item, count: u16) -> u16 {
        let mut left = count;
        for stack in self.slots.iter_mut().flatten() {
            if stack.item == item && left > 0 {
                let room = item.stack_limit() - stack.count;
                let moved = room.min(left);
                stack.count += moved;
                left -= moved;
            }
        }
        for slot in self.slots.iter_mut().filter(|slot| slot.is_none()) {
            if left == 0 {
                break;
            }
            let moved = item.stack_limit().min(left);
            *slot = Some(Stack { item, count: moved });
            left -= moved;
        }
        left
    }

    pub fn position(&self, item: Item) -> Option<usize> {
        self.slots
            .iter()
            .position(|slot| slot.is_some_and(|stack| stack.item == item))
    }

    pub fn has_room_for(&self, item: Item) -> bool {
        self.slots.iter().any(|slot| match slot {
            None => true,
            Some(stack) => stack.item == item && stack.count < item.stack_limit(),
        })
    }

    pub fn use_held(&mut self) -> Option<Item> {
        let slot = &mut self.slots[self.selected];
        let stack = slot.as_mut()?;
        let item = stack.item;
        if !item.is_tool() {
            stack.count -= 1;
            if stack.count == 0 {
                *slot = None;
            }
        }
        Some(item)
    }

    pub fn swap(&mut self, first: usize, second: usize) {
        let (Some(a), Some(b)) = (self.slots[first], self.slots[second]) else {
            self.slots.swap(first, second);
            return;
        };
        if a.item == b.item && first != second {
            let room = b.item.stack_limit() - b.count;
            let moved = room.min(a.count);
            self.slots[second] = Some(Stack {
                count: b.count + moved,
                ..b
            });
            self.slots[first] = (a.count > moved).then_some(Stack {
                count: a.count - moved,
                ..a
            });
        } else {
            self.slots.swap(first, second);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_morning_starts_with_tools_in_the_hotbar_and_bread_at_hand() {
        let inventory = Inventory::starting();
        let hotbar: Vec<Item> = (0..HOTBAR)
            .filter_map(|index| inventory.slot(index).map(|stack| stack.item))
            .collect();
        assert_eq!(
            hotbar,
            [Item::Axe, Item::Hoe, Item::WateringCan, Item::Bread]
        );
        assert_eq!(inventory.held(), Some(Item::Axe));
    }

    #[test]
    fn goods_fill_existing_stacks_before_taking_a_new_slot() {
        let mut inventory = Inventory::starting();
        assert_eq!(inventory.add(Item::Wood, 70), 0);
        let wood: Vec<u16> = (0..SLOTS)
            .filter_map(|index| inventory.slot(index))
            .filter(|stack| stack.item == Item::Wood)
            .map(|stack| stack.count)
            .collect();
        assert_eq!(wood, [64, 6]);
    }

    #[test]
    fn a_full_bag_hands_back_what_does_not_fit() {
        let mut inventory = Inventory::starting();
        inventory.add(Item::Stone, 64);
        inventory.add(Item::Clay, 64);
        assert_eq!(inventory.add(Item::Worm, 65), 1);
        assert!(!inventory.has_room_for(Item::Crystal));
        assert!(!inventory.has_room_for(Item::Worm));
        assert!(inventory.has_room_for(Item::Bread));
    }

    #[test]
    fn eating_bread_spends_it_but_tools_last_forever() {
        let mut inventory = Inventory::starting();
        inventory.select(3);
        for _ in 0..3 {
            assert_eq!(inventory.use_held(), Some(Item::Bread));
        }
        assert_eq!(inventory.use_held(), None);
        inventory.select(0);
        assert_eq!(inventory.use_held(), Some(Item::Axe));
        assert_eq!(inventory.use_held(), Some(Item::Axe));
    }

    #[test]
    fn swapping_equal_goods_merges_them() {
        let mut slots = [None; SLOTS];
        slots[0] = Some(Stack {
            item: Item::Wood,
            count: 60,
        });
        slots[1] = Some(Stack {
            item: Item::Wood,
            count: 10,
        });
        let mut inventory = Inventory { slots, selected: 0 };
        inventory.swap(1, 0);
        assert_eq!(inventory.slot(0).map(|stack| stack.count), Some(64));
        assert_eq!(inventory.slot(1).map(|stack| stack.count), Some(6));
    }

    #[test]
    fn the_selection_wraps_around_the_hotbar() {
        let mut inventory = Inventory::starting();
        inventory.select_next(-1);
        assert_eq!(inventory.selected_index(), HOTBAR - 1);
        inventory.select_next(1);
        assert_eq!(inventory.selected_index(), 0);
    }
}
