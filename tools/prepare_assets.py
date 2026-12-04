#!/usr/bin/env python3
"""EAI pipeline: baca asset pack v03 (zip/folder), salin aset yang dipakai TANPA mengubah isinya,
bangun atlas blok versi extended (tile asli dipertahankan byte-per-byte + strip animasi + tile tambahan),
atlas ikon UI, dan tulis manifest hash.  Pemakaian:
    python tools/prepare_assets.py --src voxelnest_lite_assets_v03.zip
"""
import argparse, hashlib, json, os, shutil, sys, tempfile, zipfile
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
T = 16

def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()[:16]

def locate(src: Path) -> Path:
    if src.is_file():
        tmp = Path(tempfile.mkdtemp()); zipfile.ZipFile(src).extractall(tmp); src = tmp
    for p in [src, *src.rglob("voxelnest")]:
        if (p / "05_final").exists(): return p
    sys.exit("05_final tidak ditemukan di sumber aset")

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("--src", required=True); a = ap.parse_args()
    S = locate(Path(a.src)); F = S / "05_final"; M = S / "06_metadata"
    A = ROOT / "assets"; D = ROOT / "data"
    for d in ["textures", "models/mobs", "models/player", "models/villagers", "ui", "audio"]: (A / d).mkdir(parents=True, exist_ok=True)
    manifest = {"source": str(a.src), "copied": {}}

    # 1) model rigged (GLB + animasi + skin ikut tertanam di GLB) -- salin apa adanya
    inv = json.load(open(M / "asset_inventory_v03.json"))["assets"]
    mobs = [x for x in inv if x["type"] == "rig" and x["id"] not in ("player", "villager_man", "villager_woman")]
    for x in mobs:
        src = F / "rigged" / x["id"] / f"{x['id']}_rigged.glb"; dst = A / "models/mobs" / f"{x['id']}.glb"
        shutil.copy2(src, dst); manifest["copied"][str(dst.relative_to(ROOT))] = sha(src)
        shutil.copy2(F / "rigged" / x["id"] / f"{x['id']}_anim.json", D / "rig" / f"{x['id']}_anim.json") if (D / "rig").exists() else None
    for pth, dstdir in [(F / "player", "models/player"), (F / "villagers", "models/villagers")]:
        for g in pth.glob("*_rigged.glb"):
            dst = A / dstdir / g.name; shutil.copy2(g, dst); manifest["copied"][str(dst.relative_to(ROOT))] = sha(g)

    # 2) atlas blok extended
    base = Image.open(F / "atlas/blocks_atlas.png").convert("RGBA"); meta = json.load(open(M / "blocks_atlas.json"))
    W, H0 = base.size; cols = W // T
    strips = sorted((F / "blocks/anim").glob("*_anim.png"))
    bands = (len(strips) + cols - 1) // cols
    extra_names = ["water", "garden_plot_wet", "wheat_0", "wheat_1", "wheat_2", "wheat_3", "carrot_0", "carrot_1", "carrot_2", "carrot_3",
                   "berry_0", "berry_1", "berry_2", "berry_3", "oak_sapling", "pine_sapling"] + [f"crack_{i}" for i in range(10)]
    extra_rows = (len(extra_names) + cols - 1) // cols
    H = H0 + bands * 4 * T + extra_rows * T
    atlas = Image.new("RGBA", (W, H), (0, 0, 0, 0)); atlas.paste(base, (0, 0))
    tiles = {k: {"x": v["x"], "y": v["y"], "frames": 1} for k, v in meta["tiles"].items()}
    for i, p in enumerate(strips):
        name = p.name[:-len("_anim.png")]
        im = Image.open(p).convert("RGBA"); fr = im.height // T
        x, y = (i % cols) * T, H0 + (i // cols) * 4 * T
        atlas.paste(im, (x, y)); assert name in tiles, name
        tiles[name] = {"x": x, "y": y, "frames": fr}
    ey = H0 + bands * 4 * T
    from gen_extra_tiles import make_extra_tiles   # tile tambahan (air, tanaman, retakan) dgn Style DNA
    ex = make_extra_tiles(base, meta, Image.open(F / "atlas/items_atlas.png").convert("RGBA"), json.load(open(M / "items_atlas.json")), extra_names)
    for i, n in enumerate(extra_names):
        x, y = (i % cols) * T, ey + (i // cols) * T
        atlas.paste(ex[n], (x, y)); tiles[n] = {"x": x, "y": y, "frames": 1}
    atlas.save(A / "textures/blocks_atlas.png")
    out = {"image": "textures/blocks_atlas.png", "size": [W, H], "tile": T, "anim_fps": 5.0,
           "tiles": {k: {**v, "uv": [v["x"] / W, v["y"] / H, (v["x"] + T) / W, (v["y"] + T) / H]} for k, v in tiles.items()},
           "extra_tiles": extra_names}
    json.dump(out, open(D / "atlas_blocks.json", "w"), indent=1)

    # 3) atlas ikon UI (32x32 per sel): ikon iso blok + item (x2 nearest)
    items = json.load(open(M / "items_atlas.json")); iat = Image.open(F / "atlas/items_atlas.png").convert("RGBA")
    blocks = [x for x in json.load(open(M / "asset_inventory.json"))["assets"] if x["type"] == "block"]
    names, imgs = [], []
    for it, v in items["tiles"].items():
        names.append(it); imgs.append(iat.crop((v["x"], v["y"], v["x"] + 16, v["y"] + 16)).resize((32, 32), Image.NEAREST))
    for b in blocks:
        p = F / f"blocks/icons/{b['id']}_icon.png"; names.append("blk_" + b["id"]); imgs.append(Image.open(p).convert("RGBA"))
    for n in extra_names:
        if n.startswith(("wheat", "carrot", "berry", "oak_sapling", "pine_sapling")):
            names.append("tile_" + n); imgs.append(ex[n].resize((32, 32), Image.NEAREST))
    names.append("tile_water"); imgs.append(ex["water"].resize((32, 32), Image.NEAREST))
    ic = 16; rows = (len(imgs) + ic - 1) // ic
    ia = Image.new("RGBA", (ic * 32, rows * 32), (0, 0, 0, 0))
    for i, im in enumerate(imgs): ia.paste(im, ((i % ic) * 32, (i // ic) * 32))
    ia.save(A / "textures/icons_atlas.png")
    json.dump({"image": "textures/icons_atlas.png", "cell": 32, "cols": ic, "rows": rows, "index": {n: i for i, n in enumerate(names)}},
              open(D / "atlas_icons.json", "w"), indent=1)

    # 4) tekstur sky + skin pemain/villager portrait untuk menu
    shutil.copy2(F / "player/player_portrait.png", A / "ui/player_portrait.png")
    json.dump(manifest, open(D / "asset_manifest.json", "w"), indent=1)
    print(f"OK: {len(manifest['copied'])} model, atlas {W}x{H}, {len(strips)} strip animasi, {len(extra_names)} tile tambahan, {len(imgs)} ikon")

if __name__ == "__main__": main()
