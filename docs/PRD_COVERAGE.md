# Cakupan PRD v0.2.0 & status verifikasi

## Status verifikasi (jujur)
| Hal | Status |
|---|---|
| Logika inti (dunia, crafting, furnace, simpan/muat, AI 16 mob, item dapat diperoleh) | **Teruji otomatis** (9 tes `cargo test`, lolos) |
| Data/aset ↔ PRD (68 block, 84 item, 16 mob, alpha core 12/20/5, hash aset asli) | **Divalidasi** `tools/validate_project.py` |
| Render, shader, HUD, menu, inventaris, kematian, model & animasi GLB | **Dijalankan di Linux (Xvfb + Vulkan perangkat lunak)**, tangkapan layar di `docs/screenshots/` |
| Kontrol sentuh multi-touch | **Belum diuji di perangkat** (hit-test dihitung dari tata letak yang sama dengan UI; hanya keyboard/mouse yang dijalankan) |
| APK Android / GitHub Actions | **Belum pernah dijalankan** (sandbox tanpa Android SDK). Konfigurasi cargo-apk & workflow ditulis tetapi tidak terverifikasi — perbaikan kecil pada run pertama CI mungkin diperlukan |
| Performa di ponsel nyata | **Belum diukur**. Jarak pandang default Android 4 chunk (bisa diubah di menu Jeda) |

## Cakupan per bagian PRD
- §1–2 Dunia 3D prosedural berbasis seed, 1st/3rd person, simpan/lanjut, Survival (health, hunger, inventory, equipment) & Creative (katalog semua item, terbang, tanpa hunger): **ada**.
- §3 Interaksi blok (hancur/pasang/blok fungsional), crafting (74 resep + hand-crafting vs Workbench), furnace (11 resep), siklus siang-malam 20 menit, perilaku mob adaptif: **ada**.
- §4 Biome Plains/Forest/Desert/Mountain + gua + bijih + danau: **ada** (resource PRD termasuk Wild Berries, Amber, Fine/Red Sand, Clay, Quartz, Luminite, Volcanic Core). PRD menyebut "Pack Goat" di Mountain; makhluk itu tidak ada di katalog mob/aset, jadi tidak dibuat.
- §5 68 block: seluruhnya ada; blok khusus diimplementasikan: Echo Stone (merekam & memutar ulang suara sekitar), Glow Moss (menyala hanya di tempat teduh/gelap), Living Root (menyebar pelan, dibatasi), Thermal Rock (hangat + melelehkan salju/es), Wind Chime (bereaksi angin), Memory Crystal (menyimpan posisi → kompas), Soft Moss (jatuh tanpa damage), Pulse Crystal (denyut berkala yang mengaktifkan lampu/echo/chime).
- §6 84 item: seluruhnya ada & dapat diperoleh (dijamin tes). §7 16 mob dengan AI khas masing-masing dan memori adaptif (rasa takut, kewaspadaan wilayah, alarm kawanan). §8 adaptive behavior: ada (simpan di save).
- §9 Resep dasar: ada; angka bahan tambahan = balancing (PRD menyerahkannya).
- §11 Identitas visual/audio: aset v03 dipakai apa adanya; audio dibuat prosedural karena paket v03 tidak memuat audio.

## Keputusan di luar teks PRD (alasan)
1. **Air, tanaman (gandum/wortel/semak beri ×4 tahap), sapling, retakan blok, tile Garden Plot basah** — dibutuhkan fitur PRD (Pond Duck, Garden Plot, Seed Items, Water Bucket) tetapi tidak ada di paket v03 → dibuat lewat `tools/gen_extra_tiles.py` dengan Style DNA yang sama. Tile asli tidak diubah.
2. **Villager (4 varian)**: hanya berjalan di sekitar gubuk, bereaksi (bicara/mengangguk/menggeleng) saat disentuh. Tidak ada dagang/quest karena PRD tidak mendefinisikannya.
3. **Wheat Seeds → Bread** dan **3 Iron Ingot → Water Bucket (isi ulang tak terbatas)**, **Hide/Cave Hide → Leather** via furnace: PRD tidak menyediakan item Wheat/Bucket kosong/penyamakan.
4. **Rain Collector** terisi 1 air per 90 dtk di tempat terbuka (PRD tidak mendefinisikan cuaca).
5. Resep, kekerasan blok, durabilitas, damage, laju drop: nilai balancing awal di `tools/build_content.py`.

## Keterbatasan yang diketahui
- Tidak ada musik (hanya SFX & ambient). Tidak ada multiplayer (di luar PRD).
- Cairan statis (air tidak mengalir). Pohon tidak membusuk daunnya bila batang dihancurkan.
- Pencahayaan dihitung per chunk (smooth lighting + AO); tidak ada bayangan dinamis.
- Mob di luar chunk termuat tidak disimulasikan; mob jauh (>80 blok) dihapus.
- Shader memakai satu atlas; `Rain/cuaca` tidak ada.
