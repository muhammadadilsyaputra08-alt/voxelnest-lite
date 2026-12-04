#!/usr/bin/env python3
"""Validasi proyek tanpa mesin game: konsistensi data JSON <-> aset <-> PRD v0.2.0. Keluar non-zero bila ada masalah."""
import json, sys, hashlib
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent; D = ROOT / "data"; A = ROOT / "assets"
err = []
def need(c, m):
    if not c: err.append(m)
L = lambda n: json.load(open(D / n))
blocks, items, mobs, rec, atlas, icons, mani = L("blocks.json"), L("items.json"), L("mobs.json"), L("recipes.json"), L("atlas_blocks.json"), L("atlas_icons.json"), L("asset_manifest.json")
# jumlah sesuai PRD (68 block, 84 item non-blok, 16 mob; alpha core 12/20/5)
need(len([b for b in blocks if not b["category"].startswith("Extra")]) == 68, "jumlah block PRD != 68")
need(len([i for i in items if i["kind"] != "block"]) >= 84, "item < 84")
need(len(mobs) == 16, "mob != 16")
need(sum(b["alpha_core"] for b in blocks) == 12 and sum(i["alpha_core"] for i in items if i["kind"] != "block") == 20 and sum(m["alpha_core"] for m in mobs) == 5, "alpha core tidak sesuai PRD")
# tile & ikon
for b in blocks:
    for k, t in b["tiles"].items():
        if t: need(t in atlas["tiles"], f"tile hilang: {b['id']}.{k}={t}")
for i in items: need(i["icon"] in icons["index"], f"ikon hilang: {i['id']}")
for m in mobs: need((ROOT / "assets" / m["model"]).exists(), f"model hilang: {m['id']}")
for v in json.load(open(D / "villagers.json")): need((A / v["model"]).exists(), f"model villager hilang: {v['id']}")
need((A / "models/player/player_rigged.glb").exists(), "model player hilang")
need((A / atlas["image"]).exists() and (A / "textures/icons_atlas.png").exists(), "atlas hilang")
# audio untuk setiap mob + material
for m in mobs:
    for s in ("idle", "hurt"): need((A / f"audio/{m['sound']}_{s}.wav").exists(), f"audio hilang: {m['sound']}_{s}")
for mat in ("stone", "dirt", "grass", "sand", "wood", "gravel", "snow", "glass", "leaves", "metal", "crystal", "water"):
    for p in ("dig", "step", "place"): need((A / f"audio/{p}_{mat}.wav").exists(), f"audio hilang: {p}_{mat}")
for b in blocks: need(b["sound"] in ("stone", "dirt", "grass", "sand", "wood", "gravel", "snow", "glass", "leaves", "metal", "crystal", "water"), f"material suara tak dikenal: {b['id']}")
# aset asli tidak boleh berubah (hash terhadap manifest)
for rel, h in mani["copied"].items():
    p = ROOT / rel
    need(p.exists() and hashlib.sha256(p.read_bytes()).hexdigest()[:16] == h, f"aset berubah/hilang: {rel}")
# resep
ids = {i["id"] for i in items}
for r in rec["crafting"]:
    need(r["out"] in ids and all(a in ids for a, _ in r["ingredients"]), f"resep rusak: {r['out']}")
for s in rec["smelting"]: need(s["input"] in ids and s["output"] in ids, f"peleburan rusak: {s}")
for r in ("android/res/mipmap-xxxhdpi/ic_launcher.png",): need((ROOT / r).exists(), f"{r} hilang")
if err: print("GAGAL:\n - " + "\n - ".join(err)); sys.exit(1)
print(f"OK: {len(blocks)} blok, {len(items)} item, {len(mobs)} mob, {len(rec['crafting'])} resep, {len(mani['copied'])} aset asli terverifikasi hash")
