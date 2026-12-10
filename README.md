# Clumps (Horizon Rust Mod)

A native Rust port of **Clumps** for **Horizon** (`horizon-rust/horizon`). Merges nearby experience orbs of any value into a single XP orb, reducing entity lag and speeding up XP collection.

- **Author:** Viush (Mod manifest author: `NotViush`)
- **Mod ID:** `clumps`
- **Version:** `0.1.0`
- **License:** MIT
- **Target Game / Horizon SDK:** Minecraft `26.3` / Horizon commit `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (Nightly `2026-11-22`)

## How It Works
- Overrides `Hooks::experience_orb_can_merge` so nearby XP orbs of different values can merge as long as their combined value stays within `i16::MAX` (`32,767`).
- Overrides `Hooks::experience_orb_merge` to sum `(into_value * into_count + from_value * from_count)` into a single orb via `ServerHost::set_experience_orb` (resetting age so the clump doesn't immediately despawn).

## Installation (Easy Horizon / Horizon Launcher)
1. Place `clumps-0.1.0.hmod` in your Horizon instance's `horizon-native-mods/` folder.
2. Open **Easy Horizon**, turn **Clumps** **On**, and click **Build** (using the `Nov 22` / `f1bb66f` Horizon build).

## Running Unit Tests
```sh
rustc --test --edition 2024 src/merge.rs -o merge_test
./merge_test
```
