# VoxelNest Lite v0.5.0

3D Voxel Sandbox / Survival / Creative — Android landscape, offline.

PRD: Game Concept & Content Catalog v0.2.0 Asset-Aligned + asset pack v03.

## Features

- Procedural voxel world (7×7 chunks) with **atlas-textured** blocks
- Dig / place + dirty remesh
- Player + 5 Alpha **GLB models**
- Touch: virtual joystick + DIG / PLACE / JUMP / INV buttons
- Inventory panel (E), crafting (R), save (F5) / load (F9)
- Survival vitals, day/night, basic Adaptive AI
- Android Gradle skeleton + GitHub Actions NDK workflow

## Run (desktop)

```bash
# Rust ≥ 1.79, Bevy 0.14
cargo run --features desktop
```

| Key | Action |
|-----|--------|
| WASD | Move |
| Mouse | Look |
| LMB / X | Dig |
| RMB / C | Place |
| 1–9 | Hotbar |
| Space | Jump |
| R | Craft |
| E | Inventory panel |
| F5 / F9 | Save / Load |

## Android

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -o android/app/src/main/jniLibs build --release
```
See `android/README.md`. Manifest is landscape + fullscreen.

## Layout (clean)

```
src/                 Rust source (systems, world, ui, data)
assets/textures/     blocks_atlas.png, items_atlas.png
assets/models/       player + 5 Alpha mob GLBs
data/                atlas JSON, asset inventory
android/             Gradle skeleton (landscape)
.github/workflows/   NDK + smoke CI
tools/               validate_alpha.py
```

## License

MIT (code). Asset pack under original terms.
