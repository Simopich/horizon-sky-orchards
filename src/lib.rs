//! Sky Orchards (`MIT`, pure `horizon-mod-api`).
//!
//! Ten clean-room SkyFactory 4-style resource tree tiers for Skyblock:
//! Dirt -> Petrified -> Clay -> Gravel -> Sand -> Coal -> Copper -> Iron -> Gold -> Diamond.

use mod_api::{
    Block, BlockPart, BlockUpdateFlags, BlocksEvent, Flow, Hooks, IsBonemealSuccessEvent,
    IsValidBonemealTargetEvent, Item, ItemsEvent, LevelRandomHost, LevelSide, LevelWriteHost,
    PerformBonemealEvent, RandomSource, RandomTickEvent, RandomTicks, Registrar,
    RegistrationContext,
};

pub const MOD_ID: &str = "sky_orchards";
pub const TRUNK_HEIGHT: i32 = 4;
pub const RANDOM_TICK_DENOMINATOR: i32 = 7;
pub const BONEMEAL_SUCCESS_CHANCE: f32 = 0.45;

/// Static definition for one resource tree tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TierSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub log_block: &'static str,
    pub resource_item: &'static str,
    pub resource_count: u8,
    pub smelted: bool,
}

pub const TIERS: &[TierSpec] = &[
    TierSpec {
        id: "dirt",
        display_name: "Dirt",
        log_block: "minecraft:oak_log",
        resource_item: "minecraft:dirt",
        resource_count: 4,
        smelted: false,
    },
    TierSpec {
        id: "petrified",
        display_name: "Petrified",
        log_block: "minecraft:oak_log",
        resource_item: "minecraft:cobblestone",
        resource_count: 4,
        smelted: false,
    },
    TierSpec {
        id: "clay",
        display_name: "Clay",
        log_block: "minecraft:birch_log",
        resource_item: "minecraft:clay_ball",
        resource_count: 4,
        smelted: false,
    },
    TierSpec {
        id: "gravel",
        display_name: "Gravel",
        log_block: "minecraft:spruce_log",
        resource_item: "minecraft:gravel",
        resource_count: 4,
        smelted: false,
    },
    TierSpec {
        id: "sand",
        display_name: "Sand",
        log_block: "minecraft:birch_log",
        resource_item: "minecraft:sand",
        resource_count: 4,
        smelted: false,
    },
    TierSpec {
        id: "coal",
        display_name: "Coal",
        log_block: "minecraft:spruce_log",
        resource_item: "minecraft:coal",
        resource_count: 2,
        smelted: true,
    },
    TierSpec {
        id: "copper",
        display_name: "Copper",
        log_block: "minecraft:acacia_log",
        resource_item: "minecraft:raw_copper",
        resource_count: 2,
        smelted: true,
    },
    TierSpec {
        id: "iron",
        display_name: "Iron",
        log_block: "minecraft:oak_log",
        resource_item: "minecraft:raw_iron",
        resource_count: 2,
        smelted: true,
    },
    TierSpec {
        id: "gold",
        display_name: "Gold",
        log_block: "minecraft:birch_log",
        resource_item: "minecraft:raw_gold",
        resource_count: 2,
        smelted: true,
    },
    TierSpec {
        id: "diamond",
        display_name: "Diamond",
        log_block: "minecraft:birch_log",
        resource_item: "minecraft:diamond",
        resource_count: 1,
        smelted: true,
    },
];

/// Lookup a tier specification from a sapling block ID (`sky_orchards:<tier>_sapling`).
pub fn tier_from_sapling(block_id: &str) -> Option<&'static TierSpec> {
    let short = block_id.strip_prefix("sky_orchards:")?;
    let tier_id = short.strip_suffix("_sapling")?;
    TIERS.iter().find(|t| t.id == tier_id)
}

/// Kind of block placed by [`tree_placements`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeBlockKind {
    Log,
    Leaves,
}

/// A single block placement relative to world coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreePlacement {
    pub pos: [i32; 3],
    pub kind: TreeBlockKind,
}

/// Computes the compact miniature orchard tree layout rooted at `origin`.
///
/// Layout (for `trunk_height = 4`):
/// - Logs at `y + 0 .. y + trunk_height`
/// - Lower canopy at `y + trunk_height - 2` and `y + trunk_height - 1`: 5×5 minus corners
/// - Upper canopy at `y + trunk_height`: 3×3 square
/// - Crown at `y + trunk_height + 1`: plus shape (`(0,0)` and orthogonal neighbors)
pub fn tree_placements(origin: [i32; 3], trunk_height: i32) -> Vec<TreePlacement> {
    let h = trunk_height.max(3);
    let [ox, oy, oz] = origin;
    let mut out = Vec::with_capacity(h as usize + 56);

    for dy in 0..h {
        out.push(TreePlacement {
            pos: [ox, oy + dy, oz],
            kind: TreeBlockKind::Log,
        });
    }

    // Two wide lower canopy layers (5x5 minus corners, skipping center log).
    for dy in [h - 2, h - 1] {
        for dx in -2_i32..=2 {
            for dz in -2_i32..=2 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                if dx.abs() == 2 && dz.abs() == 2 {
                    continue;
                }
                out.push(TreePlacement {
                    pos: [ox + dx, oy + dy, oz + dz],
                    kind: TreeBlockKind::Leaves,
                });
            }
        }
    }

    // Upper 3x3 layer directly above trunk.
    for dx in -1..=1 {
        for dz in -1..=1 {
            out.push(TreePlacement {
                pos: [ox + dx, oy + h, oz + dz],
                kind: TreeBlockKind::Leaves,
            });
        }
    }

    // Plus-shaped crown at top.
    for (dx, dz) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
        out.push(TreePlacement {
            pos: [ox + dx, oy + h + 1, oz + dz],
            kind: TreeBlockKind::Leaves,
        });
    }

    out
}

fn is_replaceable_air(block_name: Option<&str>) -> bool {
    matches!(
        block_name,
        Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
    )
}

fn can_grow_at(level: &dyn LevelWriteHost, origin: [i32; 3], trunk_height: i32) -> bool {
    let [ox, oy, oz] = origin;
    for dy in 1..trunk_height {
        let Some(state) = level.block_state([ox, oy + dy, oz]) else {
            return false;
        };
        if !is_replaceable_air(level.state_block(state)) {
            return false;
        }
    }
    true
}

fn grow_tree(level: &mut dyn LevelWriteHost, origin: [i32; 3], tier: &TierSpec) -> bool {
    if !can_grow_at(level, origin, TRUNK_HEIGHT) {
        return false;
    }

    let Some(log_state) = level.block_state_id(tier.log_block) else {
        return false;
    };
    let leaves_id = format!("{MOD_ID}:{}_leaves", tier.id);
    let Some(leaves_state) = level.block_state_id(&leaves_id) else {
        return false;
    };

    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let mut placed_any = false;

    for placement in tree_placements(origin, TRUNK_HEIGHT) {
        match placement.kind {
            TreeBlockKind::Log => {
                placed_any |= level.set_block(placement.pos, log_state, flags);
            }
            TreeBlockKind::Leaves => {
                if let Some(existing) = level.block_state(placement.pos)
                    && is_replaceable_air(level.state_block(existing))
                {
                    placed_any |= level.set_block(placement.pos, leaves_state, flags);
                }
            }
        }
    }

    placed_any
}

/// Block behavior part attached to every `<tier>_sapling` block.
pub struct SaplingPart;

#[mod_api::horizon_part]
impl BlockPart for SaplingPart {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let Some(block_name) = level.state_block(event.state) else {
            return Flow::Continue;
        };
        let Some(tier) = tier_from_sapling(block_name) else {
            return Flow::Continue;
        };

        let should_grow = level
            .with_random(|rng| rng.next_int_bound(RANDOM_TICK_DENOMINATOR).ok() == Some(0))
            .unwrap_or(false);
        if should_grow {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            let _ = grow_tree(level, pos, tier);
        }
        Flow::Cancel
    }

    fn is_valid_bonemeal_target(
        &self,
        _level: LevelSide,
        _event: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(true)
    }

    fn is_bonemeal_success(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut IsBonemealSuccessEvent,
    ) {
        event.success = level
            .with_random(|rng| rng.next_float() < BONEMEAL_SUCCESS_CHANCE)
            .unwrap_or(false);
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        let Some(block_name) = level.state_block(event.state) else {
            return;
        };
        let Some(tier) = tier_from_sapling(block_name) else {
            return;
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let _ = grow_tree(level, pos, tier);
    }
}

#[derive(Default)]
pub struct SkyOrchards;

#[mod_api::horizon_mod]
impl Hooks for SkyOrchards {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        for tier in TIERS {
            let key = r.block_key(&format!("{MOD_ID}:{}_sapling", tier.id));
            r.block_part(key, SaplingPart);
        }
    }

    fn blocks(&self, _cx: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        for tier in TIERS {
            let mut sapling = Block::new(
                format!("{MOD_ID}:{}_sapling", tier.id),
                "minecraft:oak_sapling",
            );
            sapling.properties.hardness = Some(0.0);
            sapling.properties.explosion_resistance = Some(0.0);
            sapling.properties.occludes = Some(false);
            sapling.properties.random_ticks = Some(RandomTicks::All(true));
            event.blocks.push(sapling);

            let mut leaves = Block::new(
                format!("{MOD_ID}:{}_leaves", tier.id),
                "minecraft:oak_leaves",
            );
            leaves.properties.hardness = Some(0.2);
            leaves.properties.explosion_resistance = Some(0.2);
            leaves.properties.occludes = Some(false);
            event.blocks.push(leaves);
        }
    }

    fn items(&self, _cx: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        for tier in TIERS {
            for (suffix, template) in [
                ("acorn", "minecraft:flint"),
                ("resin", "minecraft:slime_ball"),
                ("amber", "minecraft:raw_iron"),
            ] {
                let mut item = Item::new(format!("{MOD_ID}:{}_{suffix}", tier.id), template);
                item.max_stack_size = Some(64);
                event.items.push(item);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn has_ten_unique_ordered_tiers() {
        assert_eq!(TIERS.len(), 10);
        let mut seen = HashSet::new();
        for tier in TIERS {
            assert!(seen.insert(tier.id), "duplicate tier {}", tier.id);
            assert!(tier.resource_count > 0);
            let sapling_id = format!("{MOD_ID}:{}_sapling", tier.id);
            assert_eq!(tier_from_sapling(&sapling_id), Some(tier));
        }
        assert_eq!(TIERS[0].id, "dirt");
        assert_eq!(TIERS[9].id, "diamond");
        assert!(tier_from_sapling("minecraft:oak_sapling").is_none());
        assert!(tier_from_sapling("sky_orchards:dirt_leaves").is_none());
    }

    #[test]
    fn tree_layout_has_expected_trunk_and_canopy_without_overlaps() {
        let origin = [10, 64, -5];
        let placements = tree_placements(origin, TRUNK_HEIGHT);
        let mut coords = HashSet::new();
        let mut logs = 0usize;
        let mut leaves = 0usize;

        for p in &placements {
            assert!(
                coords.insert(p.pos),
                "duplicate placement at {:?}",
                p.pos
            );
            match p.kind {
                TreeBlockKind::Log => logs += 1,
                TreeBlockKind::Leaves => leaves += 1,
            }
        }

        assert_eq!(logs, TRUNK_HEIGHT as usize);
        // 20 + 20 (lower 5x5 minus corners & center) + 9 (upper 3x3) + 5 (crown)
        assert_eq!(leaves, 54);
        assert!(placements.contains(&TreePlacement {
            pos: origin,
            kind: TreeBlockKind::Log,
        }));
        assert!(placements.contains(&TreePlacement {
            pos: [10, 64 + TRUNK_HEIGHT + 1, -5],
            kind: TreeBlockKind::Leaves,
        }));
    }

    #[test]
    fn replaceable_air_check_only_matches_air_blocks() {
        assert!(is_replaceable_air(Some("minecraft:air")));
        assert!(is_replaceable_air(Some("minecraft:cave_air")));
        assert!(is_replaceable_air(Some("minecraft:void_air")));
        assert!(!is_replaceable_air(Some("minecraft:stone")));
        assert!(!is_replaceable_air(None));
    }
}
