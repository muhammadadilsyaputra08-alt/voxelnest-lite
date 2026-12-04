# VoxelNest Lite (Rust · Bevy 0.16 · Android)

Game voxel sandbox 3D offline untuk Android berdasarkan PRD *Game Concept & Content Catalog v0.2.0 (Asset Aligned)* dan asset pack v03.

| Lapisan | Isi |
|---|---|
| `crates/voxelnest_core` | Logika game murni Rust (tanpa engine): dunia prosedural, cahaya, meshing, fisika, crafting, furnace, pertanian, AI mob adaptif, spawn, simpan/muat. **Diuji headless.** |
| `crates/voxelnest_game` | Front-end Bevy: shader terrain, streaming chunk, kontrol sentuh, HUD/menu/inventaris, entitas GLB beranimasi, audio. Target `cdylib` (Android) + `bin` (desktop). |
| `data/*.json` | Seluruh konten (block, item, mob, resep, biome, villager, atlas, konfigurasi) — data-driven. |
| `assets/` | Aset v03 **tanpa diubah** (hash di `data/asset_manifest.json`) + aset tambahan hasil pipeline gaya yang sama. |
| `tools/*.py` | Python: `prepare_assets`, `build_content`, `gen_extra_tiles`, `gen_ui_assets`, `gen_audio`, `validate_project`. |
| `.github/workflows/android.yml` | CI: validasi → tes inti → build APK (cargo-apk) → artifact. |

## Build
**Tes (cepat, tanpa GPU):** `python3 tools/validate_project.py && cargo test -p voxelnest_core --release`

**Desktop (uji):** `BEVY_ASSET_ROOT=$PWD cargo run -p voxelnest_game --release`
Kontrol desktop: WASD, mouse, Spasi lompat, Shift jongkok, Ctrl lari, klik kiri tambang/serang, klik kanan pakai/pasang, 1-9/scroll hotbar, E inventaris, F terbang (Creative), F5 kamera, Esc jeda.

**Android lokal:** pasang Android SDK + NDK, `rustup target add aarch64-linux-android`, `cargo install cargo-apk --version 0.10.0 --locked`, lalu
`cd crates/voxelnest_game && cargo apk build --release --lib` → `target/release/apk/VoxelNestLite.apk`.

**GitHub:** push ke `main`; job `apk` menghasilkan artifact `VoxelNestLite-arm64-apk`. Opsional isi secrets `ANDROID_KEYSTORE_BASE64` dan `ANDROID_KEYSTORE_PASSWORD` untuk tanda tangan sendiri (jika kosong, keystore dibuat otomatis di CI).

## Kontrol sentuh
Joystick melayang (separuh kiri layar) · geser separuh kanan = kamera · tombol **Tambang** (tahan), **Pakai/Pasang**, **Lompat**, **Jongkok**, **Lari** (toggle; juga otomatis saat joystick penuh ke depan), **Terbang** (Creative), Inventaris, Kamera 1st/3rd, Jeda. Ketuk slot hotbar untuk memilih. Auto-jump untuk tangga 1 blok.

## Regenerasi aset/data
`python tools/prepare_assets.py --src voxelnest_lite_assets_v03.zip && python tools/gen_ui_assets.py && python tools/gen_audio.py && python tools/build_content.py`

Cakupan PRD dan keterbatasan: lihat `docs/PRD_COVERAGE.md`.
