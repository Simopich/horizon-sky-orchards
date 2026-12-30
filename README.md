# Sky Orchards

Original, MIT-licensed pure Rust/WASM Horizon mod implementing SkyFactory 4-style resource trees for Skyblock.

## Tiers (10)

| # | Tier | Sapling | Output from Amber | Process | Trunk |
|---|------|---------|-------------------|---------|-------|
| 1 | Dirt | `sky_orchards:dirt_sapling` | 4× Dirt | Crafting | Oak Log |
| 2 | Petrified | `sky_orchards:petrified_sapling` | 4× Cobblestone | Crafting | Oak Log |
| 3 | Clay | `sky_orchards:clay_sapling` | 4× Clay Ball | Crafting | Birch Log |
| 4 | Gravel | `sky_orchards:gravel_sapling` | 4× Gravel | Crafting | Spruce Log |
| 5 | Sand | `sky_orchards:sand_sapling` | 4× Sand | Crafting | Birch Log |
| 6 | Coal | `sky_orchards:coal_sapling` | 2× Coal | Smelting | Spruce Log |
| 7 | Copper | `sky_orchards:copper_sapling` | 2× Raw Copper | Smelting | Acacia Log |
| 8 | Iron | `sky_orchards:iron_sapling` | 2× Raw Iron | Smelting | Oak Log |
| 9 | Gold | `sky_orchards:gold_sapling` | 2× Raw Gold | Smelting | Birch Log |
| 10 | Diamond | `sky_orchards:diamond_sapling` | 1× Diamond | Smelting | Birch Log |

## Gameplay Loop

1. Craft a **Dirt Sapling** shapelessly from `minecraft:oak_sapling` + `minecraft:dirt`.
2. Plant any `<tier>_sapling` and wait for random ticks (1 in 7 chance per tick) or right-click with Bone Meal (45% success chance per meal) to grow a compact 4-block-trunk miniature tree with `<tier>_leaves`.
3. Break `<tier>_leaves` (or let them decay) for `<tier>_acorn`, `<tier>_resin`, and `<tier>_sapling` drops.
4. Craft **Amber** from 4× `<tier>_acorn` (corners) + 5× `<tier>_resin` (plus shape).
5. Craft or smelt `<tier>_amber` into the vanilla resource, and combine acorns/resin/amber with the previous sapling to unlock the next tier.

## Content Summary

- **20 blocks**: 10 `<tier>_sapling` + 10 `<tier>_leaves`
- **30 items**: 10 `<tier>_acorn` + 10 `<tier>_resin` + 10 `<tier>_amber`
- **30 recipes**: 1 bootstrap + 9 progression saplings + 10 amber crafts + 10 amber→resource (5 shapeless crafts, 5 smelting)
- **20 loot tables**: 10 saplings + 10 leaves
- **Original 16×16 pixel-art textures**: 50 PNGs (sapling, leaves, acorn, resin, amber × 10 tiers), hand-authored via explicit pixel grids in Python with zero Mojang/vanilla pixels.

## Build & Verify

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod build --wasm
cargo horizon-mod check target/horizon-mod/sky_orchards.hmod
```

## License

MIT — Copyright (c) 2026 Simopich.
