#!/usr/bin/env python3
"""Membangun data/*.json (blocks, items, mobs, recipes, biomes, villagers) dari inventaris aset v03 + tabel gameplay (balancing).
Nilai balancing (hardness, damage, drop rate, resep) ditetapkan di sini karena PRD §9/§14.11 menyerahkannya ke balancing."""
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent; D = ROOT / "data"
SRC = ROOT / "assets_meta"          # salinan inventaris (dibuat oleh prepare_assets / disertakan di repo)
inv = json.load(open(SRC / "asset_inventory.json"))["assets"]
atlas = json.load(open(D / "atlas_blocks.json"))["tiles"]
B = {x["id"]: x for x in inv if x["type"] == "block"}; I = {x["id"]: x for x in inv if x["type"] == "item"}; M = {x["id"]: x for x in inv if x["type"] == "mob"}

# ---------------- BLOCKS ----------------
# id: (hardness, tool, tier, snd, light, extra dict)
H = lambda h, t="pickaxe", tier=0, snd="stone", light=0, **k: dict(hardness=h, tool=t, tier=tier, sound=snd, light=light, **k)
blk = {
 "grass_block": H(.6, "shovel", snd="grass", drops=[["dirt", 1, 1, 1]]), "dirt": H(.5, "shovel", snd="dirt"), "coarse_dirt": H(.6, "shovel", snd="dirt"),
 "stone": H(1.5), "deep_stone": H(3, tier=1), "sand": H(.5, "shovel", snd="sand"), "red_sand": H(.5, "shovel", snd="sand"),
 "gravel": H(.6, "shovel", snd="gravel", drops=[["flint", 1, 1, .15], ["gravel", 1, 1, .85]]), "clay": H(.6, "shovel", snd="dirt", drops=[["clay_lump", 3, 4, 1]]),
 "bedrock": H(-1), "snow": H(.2, "shovel", snd="snow", drops=[]), "ice": H(.5, snd="glass", drops=[]),
 "oak_log": H(2, "axe", snd="wood", drops=[["oak_log_item", 1, 1, 1]]), "pine_log": H(2, "axe", snd="wood"), "amber_log": H(2, "axe", snd="wood", drops=[["amber_log", 1, 1, 1], ["amber_gem", 1, 1, .25]]),
 "hollow_log": H(1.5, "axe", snd="wood"),
 "oak_leaves": H(.2, "hand", snd="leaves", drops=[["apple", 1, 1, .06], ["oak_sapling", 1, 1, .08], ["stick", 1, 2, .1]]),
 "pine_leaves": H(.2, "hand", snd="leaves", drops=[["pine_sapling", 1, 1, .08], ["stick", 1, 2, .1]]), "amber_leaves": H(.2, "hand", snd="leaves", drops=[["amber_gem", 1, 1, .03], ["stick", 1, 2, .1]]),
 "roots": H(.1, "hand", snd="grass", drops=[["fiber", 1, 2, 1]]), "vines": H(.1, "hand", snd="grass", drops=[["fiber", 1, 1, .7]]),
 "dry_bush": H(0, "hand", snd="grass", drops=[["stick", 1, 2, .8]]), "tall_grass": H(0, "hand", snd="grass", drops=[["fiber", 1, 1, .35], ["wheat_seeds", 1, 1, .1], ["carrot_seeds", 1, 1, .04]]),
 "wild_flower": H(0, "hand", snd="grass"), "red_mushroom": H(0, "hand", snd="grass"), "blue_mushroom": H(0, "hand", snd="grass", light=6),
 "coal_ore": H(3, drops=[["coal", 1, 2, 1]]), "copper_vein": H(3, tier=1), "iron_ore": H(3, tier=1, drops=[["iron_ore_item", 1, 1, 1]]), "gold_ore": H(3.5, tier=2),
 "luminite_ore": H(4, tier=2, light=9, drops=[["luminite_shard", 1, 3, 1]]), "ruby_deposit": H(4, tier=2), "quartz_deposit": H(3, tier=1, drops=[["quartz", 1, 2, 1]]),
 "volcanic_core": H(5, tier=2, light=7),
 "oak_planks": H(2, "axe", snd="wood"), "pine_planks": H(2, "axe", snd="wood"), "amber_planks": H(2, "axe", snd="wood"),
 "stone_bricks": H(2), "mossy_bricks": H(2), "fired_bricks": H(2), "sandstone": H(1.2), "polished_stone": H(2), "clear_glass": H(.3, "hand", snd="glass", drops=[]),
 "tinted_glass": H(.3, "hand", snd="glass", drops=[]), "marble": H(2.5), "luminite_glass": H(.5, "hand", snd="glass", light=10, drops=[]),
 "workbench": H(2.5, "axe", snd="wood", interact="workbench"), "stone_furnace": H(3.5, interact="furnace"), "storage_crate": H(2.5, "axe", snd="wood", interact="crate"),
 "oak_door": H(3, "axe", snd="wood", interact="door"), "reinforced_door": H(5, tier=1, snd="metal", interact="door"), "hatch": H(2, "axe", snd="wood", interact="hatch"),
 "ladder": H(.4, "axe", snd="wood"), "torch": H(0, "hand", snd="wood", light=14), "hanging_lantern": H(.5, "hand", snd="metal", light=13),
 "luminite_lamp": H(1, "hand", snd="glass", light=15), "bed": H(.6, "hand", snd="wood", interact="bed"), "rain_collector": H(1.5, "axe", snd="metal", interact="rain_collector"),
 "garden_plot": H(.6, "shovel", snd="dirt", interact="garden_plot", drops=[["dirt", 1, 1, 1]]), "compost_bin": H(1.5, "axe", snd="wood", interact="compost_bin"),
 "echo_stone": H(2.5, interact="echo_stone", snd="crystal"), "glow_moss": H(.2, "hand", snd="grass", light=8), "living_root": H(1, "axe", snd="wood"),
 "thermal_rock": H(2.5, light=5), "wind_chime": H(.2, "hand", snd="metal", interact="wind_chime"), "memory_crystal": H(3, tier=1, light=6, interact="memory_crystal", snd="crystal"),
 "soft_moss": H(.2, "hand", snd="grass"), "pulse_crystal": H(3, tier=1, light=8, snd="crystal"),
}
RENDER = {"cutout": "cube", "sprite": "cross", "door": "box"}
for k in ("roots", "vines", "dry_bush", "tall_grass", "wild_flower", "red_mushroom", "blue_mushroom"): blk[k]["render"] = "cross"
for k in ("ladder",): blk[k]["render"] = "ladder"
for k in ("torch",): blk[k]["render"] = "torch"
for k in ("hanging_lantern", "wind_chime"): blk[k]["render"] = "hanging"
blk["bed"]["render"] = "box"; blk["bed"]["box"] = [0, 0, 0, 16, 9, 16]
blk["garden_plot"]["render"] = "box"; blk["garden_plot"]["box"] = [0, 0, 0, 16, 15, 16]
blk["hatch"]["render"] = "box"; blk["hatch"]["box"] = [0, 0, 0, 16, 3, 16]
for k in ("oak_door", "reinforced_door"): blk[k]["render"] = "door"
for k in ("clear_glass", "tinted_glass", "luminite_glass", "ice", "oak_leaves", "pine_leaves", "amber_leaves"): blk[k]["transparent"] = True
for k in ("clear_glass", "tinted_glass", "luminite_glass", "ice"): blk[k]["blend"] = True
for k in ("roots", "vines", "dry_bush", "tall_grass", "wild_flower", "red_mushroom", "blue_mushroom", "ladder", "torch", "hanging_lantern", "wind_chime", "glow_moss"):
    blk[k]["solid"] = False; blk[k]["transparent"] = True
blk["glow_moss"]["render"] = "carpet"; blk["glow_moss"]["box"] = [0, 0, 0, 16, 2, 16]; blk["glow_moss"]["transparent"] = True
blk["soft_moss"]["render"] = "box"; blk["soft_moss"]["box"] = [0, 0, 0, 16, 14, 16]
blk["torch"]["item"] = "torch_item"; blk["oak_log"]["item"] = "oak_log_item"; blk["iron_ore"]["item"] = "iron_ore_item_NONE"
FUEL = {"oak_log_item": 15, "coal": 80, "stick": 5, "oak_planks": 15, "pine_planks": 15, "amber_planks": 15, "workbench": 15, "storage_crate": 15, "oak_door": 10, "wooden_pickaxe": 10, "wooden_axe": 10, "wooden_shovel": 10, "wooden_blade": 10, "wooden_hoe": 10, "pine_log": 15, "amber_log": 15, "hollow_log": 12, "ladder": 5}

def tiles_for(bid):
    t = lambda *c: next((x for x in c if x in atlas), None)
    top = t(bid + "_top", bid, bid + "_sprite", bid + "_door_top"); side = t(bid + "_side", bid, bid + "_sprite"); bot = t(bid + "_bottom", top)
    d = dict(top=top, side=side, bottom=bot)
    if bid == "stone_furnace": d.update(front="stone_furnace_front", front_on="stone_furnace_front_on")
    if bid in ("oak_door", "reinforced_door"): d.update(top=bid + "_door_top", side=bid + "_door_bottom", bottom=bid + "_door_bottom", door_upper=bid + "_door_top", door_lower=bid + "_door_bottom")
    return d

blocks = []
for bid, x in B.items():
    d = blk[bid]; e = dict(id=bid, name=x["name"], category=x["category"], alpha_core=bool(x.get("alpha_core")), render=d.get("render", "cube"),
        tiles=tiles_for(bid), hardness=d["hardness"], tool=d["tool"], tier=d["tier"], sound=d["sound"], light=d["light"],
        solid=d.get("solid", True), transparent=d.get("transparent", False), blend=d.get("blend", False), interact=d.get("interact"))
    if "box" in d: e["box"] = d["box"]
    if "drops" in d: e["drops"] = [dict(item=a, min=b, max=c, chance=p) for a, b, c, p in d["drops"]]
    if "item" in d and not d["item"].endswith("NONE"): e["item"] = d["item"]
    if bid in FUEL: e["fuel"] = FUEL[bid]
    blocks.append(e)
# blok tambahan (butuh aset visual dari pipeline tambahan: air, tanaman, sapling)
def extra(id_, name, render, tile, **k):
    blocks.append(dict(id=id_, name=name, category="Extra (diturunkan dari PRD §3.2/6.6)", alpha_core=False, render=render, tiles=dict(top=tile, side=tile, bottom=tile),
        hardness=k.pop("hardness", 0), tool="hand", tier=0, sound=k.pop("sound", "grass"), light=0, solid=k.pop("solid", False), transparent=True,
        blend=k.pop("blend", False), interact=None, **k))
extra("water", "Water", "fluid", "water", blend=True, hardness=-1, sound="water", drops=[])
for c, nm in (("wheat", "Wheat Crop"), ("carrot", "Carrot Crop"), ("berry", "Berry Bush")):
    extra(f"{c}_crop", nm, "cross", f"{c}_0", crop=c, drops=[], stages=[f"{c}_{i}" for i in range(4)])
extra("oak_sapling_block", "Oak Sapling", "cross", "oak_sapling", sapling="oak", drops=[dict(item="oak_sapling", min=1, max=1, chance=1)])
extra("pine_sapling_block", "Frostpine Sapling", "cross", "pine_sapling", sapling="pine", drops=[dict(item="pine_sapling", min=1, max=1, chance=1)])
# tile garden_plot basah ditangani lewat meta bit hydrated

# ---------------- ITEMS ----------------
T = lambda **k: dict(**k)
def tool(kind, tier): return dict(kind="tool", tool=kind, tier=tier, speed=[2, 4, 7][tier], durability=[60, 132, 251][tier], damage={"blade": [4, 5, 6], "axe": [3, 4, 5], "pickaxe": [2, 3, 4], "shovel": [2, 3, 4], "hoe": [1, 1, 2]}[kind][tier])
def food(h, s=0, heal=0, **k): return dict(kind="food", hunger=h, saturation=s, heal=heal, **k)
item_def = {}
for tier, tn in enumerate(("wooden", "stone", "iron")):
    for kind in ("pickaxe", "axe", "shovel", "hoe"): item_def[f"{tn}_{kind}"] = tool(kind, tier)
    item_def[f"{tn}_blade"] = tool("blade", tier)
item_def.update({
 "hunting_bow": dict(kind="bow", durability=200, damage=6, range=28), "stone_bolt": dict(kind="ammo", damage=3),
 "wooden_shield": dict(kind="shield", durability=120, block=.6), "iron_shield": dict(kind="shield", durability=300, block=.85),
 "leather_cap": dict(kind="armor", slot=0, defense=1, durability=55), "leather_tunic": dict(kind="armor", slot=1, defense=3, durability=80), "leather_pants": dict(kind="armor", slot=2, defense=2, durability=75), "leather_boots": dict(kind="armor", slot=3, defense=1, durability=65),
 "iron_helmet": dict(kind="armor", slot=0, defense=2, durability=165), "iron_chestplate": dict(kind="armor", slot=1, defense=6, durability=240), "iron_leggings": dict(kind="armor", slot=2, defense=5, durability=225), "iron_boots": dict(kind="armor", slot=3, defense=2, durability=195),
 "apple": food(4, 2), "wild_berries": food(2, 1), "bread": food(5, 5), "carrot": food(3, 3, plant="carrot_crop"), "raw_meat": food(2, 1), "cooked_meat": food(8, 8), "mushroom_stew": food(6, 6),
 "dried_fruit": food(3, 2), "fresh_water": food(2, 0, drink=True), "herbal_tea": food(3, 1, heal=4, drink=True),
 "wheat_seeds": dict(kind="seed", plant="wheat_crop"), "carrot_seeds": dict(kind="seed", plant="carrot_crop"), "berry_seeds": dict(kind="seed", plant="berry_crop"),
 "oak_sapling": dict(kind="seed", plant="oak_sapling_block"), "pine_sapling": dict(kind="seed", plant="pine_sapling_block"),
 "bone_meal": dict(kind="fertilizer", boost=1), "organic_fertilizer": dict(kind="fertilizer", boost=2), "water_bucket": dict(kind="bucket", stack=1),
 "compass": dict(kind="utility", stack=1), "map_fragment": dict(kind="utility"), "pocket_clock": dict(kind="utility", stack=1), "portable_lantern": dict(kind="utility", stack=1, light=11),
 "repair_kit": dict(kind="repair", amount=60), "seed_pouch": dict(kind="utility", stack=1), "creature_lure": dict(kind="lure", durability=12, stack=16), "rope": dict(kind="material"),
})
items = []; item_ids = set()
for iid, x in I.items():
    d = dict(id=iid, name=x["name"], category=x["category"], alpha_core=bool(x.get("alpha_core")), icon=iid, stack=64, kind="material"); d.update(item_def.get(iid, {}))
    if d["kind"] in ("tool", "bow", "shield", "armor"): d["stack"] = 1
    if "durability" in d and d["kind"] != "lure": d["stack"] = 1
    if iid in FUEL: d["fuel"] = FUEL[iid]
    items.append(d); item_ids.add(iid)
blockitem = {}
for b in blocks:
    place = b.get("item")
    if place: items[[i["id"] for i in items].index(place)]["places"] = b["id"]; blockitem[b["id"]] = place
    elif b["id"] in ("water",) or b["id"].endswith("_crop"): continue
    elif b["id"].endswith("_sapling_block"): items[[i["id"] for i in items].index(b["id"][:-6])]["places"] = b["id"]; blockitem[b["id"]] = b["id"][:-6]
    else:
        d = dict(id=b["id"], name=b["name"], category="Block (" + b["category"] + ")", alpha_core=b["alpha_core"], icon="blk_" + b["id"], stack=64, kind="block", places=b["id"])
        if b.get("fuel"): d["fuel"] = b["fuel"]
        items.append(d); blockitem[b["id"]] = b["id"]
for bl in blocks:
    if bl["id"] in blockitem and "item" not in bl: pass
for it in items:
    if it["kind"] == "seed" or it["id"] in ("torch_item",): it["icon"] = it["id"]
# ikon: item yang menanam tanaman memakai ikon item. blok tambahan tidak punya ikon blok.
# drops default: blok menjatuhkan item dirinya (blockitem) bila tidak ada drops & tool sesuai
for b in blocks:
    if "drops" not in b: b["drops"] = [dict(item=blockitem.get(b["id"], b["id"]), min=1, max=1, chance=1)]
    for d in b["drops"]: assert d["item"] in {i["id"] for i in items}, (b["id"], d["item"])

# ---------------- MOBS ----------------
def mob(id_, cat, hp, speed, run, flee_r, hab, **k):
    rig = json.load(open(D / "rig" / f"{id_}_anim.json")); hb = rig["hitbox_blocks"]
    d = dict(id=id_, name=M[id_]["name"], category=cat, health=hp, walk_speed=speed, run_speed=run, detect_range=flee_r, habitat=hab, alpha_core=bool(M[id_].get("alpha_core")),
             hitbox=[hb.get("width"), hb.get("height"), hb.get("length", hb.get("depth"))], clips=list(rig["clips"]), can_fly=bool(rig.get("can_fly")), model=f"models/mobs/{id_}.glb")
    d.update(k); return d
dr = lambda i, a, b, p=1: dict(item=i, min=a, max=b, chance=p)
mobs = [
 mob("meadow_deer", "passive", 10, 1.2, 4.6, 9, ["plains", "forest"], ai="skittish", group=4, drops=[dr("hide", 1, 2), dr("raw_meat", 1, 2)], sound="deer", lure="carrot"),
 mob("cluckbird", "passive", 4, 1.0, 3.4, 6, ["plains", "forest"], ai="flock", group=5, drops=[dr("feather", 1, 2), dr("raw_meat", 1, 1)], sound="cluck", lure="wheat_seeds", produces=dict(item="egg", every=240)),
 mob("woolly_sheep", "passive", 8, .9, 3.4, 7, ["plains", "mountain"], ai="follow", group=4, drops=[dr("raw_meat", 1, 2)], sound="sheep", lure="wheat_seeds", produces=dict(item="wool", every=300, shear=True)),
 mob("burrow_rabbit", "passive", 3, 1.3, 5.2, 8, ["plains", "desert", "forest"], ai="hider", group=2, drops=[dr("hide", 1, 1, .6), dr("raw_meat", 1, 1)], sound="rabbit", lure="carrot"),
 mob("pond_duck", "passive", 4, .9, 3.0, 6, ["water"], ai="aquatic_flock", group=4, drops=[dr("feather", 1, 2), dr("raw_meat", 1, 1)], sound="duck", produces=dict(item="egg", every=300)),
 mob("timber_bear", "neutral", 30, 1.0, 4.4, 10, ["forest", "mountain"], ai="territorial", damage=6, attack_range=1.9, group=1, drops=[dr("leather", 1, 2), dr("raw_meat", 2, 3)], sound="bear", lure="wild_berries"),
 mob("dusk_wolf", "neutral", 14, 1.5, 5.4, 12, ["forest", "plains", "mountain"], ai="pack", damage=3, attack_range=1.6, group=4, drops=[dr("leather", 1, 1), dr("raw_meat", 1, 2)], sound="wolf"),
 mob("amber_bee", "neutral", 3, 1.6, 3.2, 8, ["forest", "plains"], ai="pollinator", damage=1, attack_range=.9, group=3, drops=[dr("nectar", 1, 1, .5)], sound="bee"),
 mob("cave_bat", "neutral", 4, 1.5, 3.8, 7, ["cave"], ai="hanger", damage=1, attack_range=.9, group=4, drops=[], sound="bat"),
 mob("stone_turtle", "neutral", 12, .35, .9, 5, ["mountain", "water_edge"], ai="shell", group=1, drops=[dr("stone_fragment", 1, 2), dr("shell_plate", 1, 1, .6)], sound="turtle"),
 mob("hollow_walker", "hostile", 18, .9, 1.9, 14, ["plains", "forest"], ai="persistent", damage=4, attack_range=1.6, night_only=True, drops=[dr("bone", 0, 1, .5), dr("hollow_fragment", 1, 1, .5)], sound="hollow", light_fear=11),
 mob("thorn_crawler", "hostile", 10, 2.0, 4.8, 12, ["forest", "cave"], ai="skirmisher", damage=3, attack_range=1.4, drops=[dr("thorn_fragment", 1, 2, .8), dr("fiber", 0, 2, .6)], sound="crawler"),
 mob("bone_ranger", "hostile", 16, 1.1, 2.6, 18, ["mountain", "cave"], ai="ranged", damage=4, attack_range=14, drops=[dr("bone", 1, 2), dr("feather", 0, 1, .4), dr("stone_bolt", 0, 3, .6)], sound="bone"),
 mob("cave_stalker", "hostile", 14, 1.2, 3.8, 14, ["deep_cave"], ai="ambusher", damage=4, attack_range=1.7, drops=[dr("cave_hide", 1, 1, .7), dr("dark_crystal_fragment", 0, 1, .4)], sound="stalker", light_fear=8),
 mob("ember_slime", "hostile", 10, 1.0, 1.0, 11, ["hot_cave"], ai="bouncer", damage=3, attack_range=1.2, drops=[dr("ember_gel", 1, 2), dr("thermal_fragment", 0, 1, .4)], sound="slime"),
 mob("night_howler", "hostile", 20, 1.0, 3.3, 20, ["plains", "forest"], ai="sound_reactive", damage=5, attack_range=1.8, night_only=True, drops=[dr("howler_fang", 1, 1, .6), dr("dark_fiber", 1, 2, .7)], sound="howler", light_fear=0),
]
assert len(mobs) == 16
assert all(m["id"] in M for m in mobs)

# ---------------- RECIPES ----------------
R = []
def rc(out, n, ing, station="hand"): R.append(dict(out=out, count=n, ingredients=[[a, b] for a, b in ing], station=station))
rc("oak_planks", 4, [("oak_log_item", 1)]); rc("pine_planks", 4, [("pine_log", 1)]); rc("amber_planks", 4, [("amber_log", 1)])
rc("stick", 4, [("oak_planks", 2)]); rc("workbench", 1, [("oak_planks", 4)])
for w in ("oak_planks",):
    rc("wooden_axe", 1, [(w, 3), ("stick", 2)], "workbench"); rc("wooden_pickaxe", 1, [(w, 3), ("stick", 2)], "workbench"); rc("wooden_shovel", 1, [(w, 1), ("stick", 2)], "workbench")
    rc("wooden_blade", 1, [(w, 2), ("stick", 1)], "workbench"); rc("wooden_hoe", 1, [(w, 2), ("stick", 2)], "workbench")
for tn, mat in (("stone", "stone"), ("iron", "iron_ingot")):
    rc(f"{tn}_axe", 1, [(mat, 3), ("stick", 2)], "workbench"); rc(f"{tn}_pickaxe", 1, [(mat, 3), ("stick", 2)], "workbench"); rc(f"{tn}_shovel", 1, [(mat, 1), ("stick", 2)], "workbench")
    rc(f"{tn}_blade", 1, [(mat, 2), ("stick", 1)], "workbench"); rc(f"{tn}_hoe", 1, [(mat, 2), ("stick", 2)], "workbench")
rc("stone_furnace", 1, [("stone", 8)], "workbench"); rc("torch_item", 4, [("stick", 1), ("coal", 1)]); rc("stone_bricks", 4, [("stone", 4)], "workbench")
rc("hunting_bow", 1, [("stick", 3), ("fiber", 3)], "workbench"); rc("stone_bolt", 4, [("flint", 1), ("stick", 1), ("feather", 1)], "workbench")
rc("wooden_shield", 1, [("oak_planks", 6)], "workbench"); rc("iron_shield", 1, [("iron_ingot", 5), ("oak_planks", 1)], "workbench")
rc("leather_cap", 1, [("leather", 5)], "workbench"); rc("leather_tunic", 1, [("leather", 8)], "workbench"); rc("leather_pants", 1, [("leather", 7)], "workbench"); rc("leather_boots", 1, [("leather", 4)], "workbench")
rc("iron_helmet", 1, [("iron_ingot", 5)], "workbench"); rc("iron_chestplate", 1, [("iron_ingot", 8)], "workbench"); rc("iron_leggings", 1, [("iron_ingot", 7)], "workbench"); rc("iron_boots", 1, [("iron_ingot", 4)], "workbench")
rc("oak_door", 1, [("oak_planks", 6)], "workbench"); rc("reinforced_door", 1, [("iron_ingot", 3), ("oak_planks", 3)], "workbench"); rc("hatch", 2, [("oak_planks", 3)], "workbench")
rc("ladder", 3, [("stick", 7)], "workbench"); rc("storage_crate", 1, [("oak_planks", 8)], "workbench"); rc("bed", 1, [("oak_planks", 3), ("wool", 3)], "workbench")
rc("pine_planks", 4, [("pine_log", 1)]); rc("rope", 1, [("fiber", 3)]); rc("clear_glass", 2, [("sand", 2)], "workbench")  # kaca dibuat di furnace (lihat smelting); resep ini dipertahankan hanya untuk dekor via tinted
R.pop()  # hapus resep kaca workbench; kaca = smelting pasir
rc("tinted_glass", 2, [("clear_glass", 2), ("coal", 1)], "workbench"); rc("marble", 2, [("quartz", 2), ("stone", 2)], "workbench"); rc("polished_stone", 2, [("stone", 2)], "workbench")
rc("mossy_bricks", 2, [("stone_bricks", 2), ("soft_moss", 1)], "workbench"); rc("sandstone", 2, [("sand", 4)], "workbench")
rc("hanging_lantern", 1, [("iron_ingot", 1), ("torch_item", 1), ("rope", 1)], "workbench"); rc("luminite_lamp", 1, [("luminite_shard", 3), ("clear_glass", 1)], "workbench")
rc("luminite_glass", 2, [("luminite_shard", 1), ("clear_glass", 2)], "workbench"); rc("portable_lantern", 1, [("iron_ingot", 1), ("torch_item", 1), ("clear_glass", 1)], "workbench")
rc("rain_collector", 1, [("iron_ingot", 3), ("oak_planks", 2)], "workbench"); rc("compost_bin", 1, [("oak_planks", 6), ("fiber", 2)], "workbench")
rc("water_bucket", 1, [("iron_ingot", 3)], "workbench"); rc("compass", 1, [("iron_ingot", 3), ("luminite_shard", 1)], "workbench"); rc("pocket_clock", 1, [("gold_ingot", 3), ("quartz", 1)], "workbench")
rc("map_fragment", 1, [("fiber", 4), ("coal", 1)], "workbench"); rc("seed_pouch", 1, [("leather", 2), ("rope", 1)], "workbench"); rc("repair_kit", 1, [("iron_ingot", 1), ("leather", 1), ("stick", 2)], "workbench")
rc("creature_lure", 4, [("wild_berries", 1), ("wheat_seeds", 1), ("fiber", 1)], "workbench"); rc("bread", 1, [("wheat_seeds", 3)], "workbench")
rc("mushroom_stew", 1, [("red_mushroom", 1), ("blue_mushroom", 1), ("fresh_water", 1)], "workbench"); rc("dried_fruit", 2, [("apple", 1)], "workbench")
rc("herbal_tea", 1, [("fresh_water", 1), ("wild_flower", 1), ("fiber", 1)], "workbench"); rc("fresh_water", 2, [("water_bucket", 1)], "hand")
rc("bone_meal", 3, [("bone", 1)]); rc("organic_fertilizer", 1, [("fiber", 4), ("wild_berries", 1)], "workbench"); rc("seed_pouch", 1, [("leather", 2), ("rope", 1)], "workbench"); R.pop()
rc("garden_plot", 1, [("dirt", 2)]); R.pop()  # garden plot dibuat dengan cangkul, bukan crafting
rc("wind_chime", 1, [("iron_ingot", 1), ("stick", 2), ("rope", 1)], "workbench"); rc("echo_stone", 1, [("stone", 2), ("quartz", 1)], "workbench")
rc("memory_crystal", 1, [("quartz", 2), ("luminite_shard", 1)], "workbench"); rc("pulse_crystal", 1, [("quartz", 2), ("luminite_shard", 1), ("coal", 1)], "workbench")
rc("thermal_rock", 1, [("stone", 2), ("ember_gel", 1)], "workbench"); rc("soft_moss", 2, [("glow_moss", 1), ("fiber", 1)], "workbench")
rc("amber_gem", 1, [("amber_planks", 1)]); R.pop()
for a, b in (("oak_planks", "oak_planks"),): pass
SMELT = [("iron_ore_item", "iron_ingot", 10), ("copper_vein", "copper_ingot", 10), ("gold_ore", "gold_ingot", 12), ("raw_meat", "cooked_meat", 8), ("clay_lump", "fired_bricks", 8),
         ("sand", "clear_glass", 8), ("hide", "leather", 6), ("cave_hide", "leather", 8), ("oak_log_item", "coal", 10), ("wild_berries", "dried_fruit", 6), ("pine_log", "coal", 10)]
smelting = [dict(input=i, output=o, time=t) for i, o, t in SMELT]
# fired_bricks sebagai blok: "Clay Lump dapat diproses menjadi Fired Bricks" (PRD 6.8)
for s in smelting:
    for k in ("input", "output"): assert s[k] in {i["id"] for i in items}, s
for r in R:
    assert r["out"] in {i["id"] for i in items}, r["out"]
    for a, _ in r["ingredients"]: assert a in {i["id"] for i in items}, (r["out"], a)
compost = dict(accept=["fiber", "wild_berries", "apple", "carrot", "wheat_seeds", "oak_leaves", "tall_grass", "roots", "red_mushroom", "blue_mushroom", "bone_meal_NONE"], per_fertilizer=4)
compost["accept"] = [a for a in compost["accept"] if a in {i["id"] for i in items}]

BIOMES = [
 dict(id="plains", name="Plains", surface="grass_block", sub="dirt", base=30, amp=5, tree="oak", tree_density=.004, flora=["tall_grass", "wild_flower"], flora_density=.14, mobs=["meadow_deer", "cluckbird", "burrow_rabbit", "woolly_sheep", "amber_bee"], fog=[0.62, 0.78, 0.95]),
 dict(id="forest", name="Forest", surface="grass_block", sub="dirt", base=31, amp=6, tree="oak", tree_density=.045, flora=["tall_grass", "roots", "red_mushroom", "blue_mushroom", "wild_flower", "berry_crop", "berry_crop"], flora_density=.1, mobs=["timber_bear", "dusk_wolf", "meadow_deer", "amber_bee", "burrow_rabbit"], fog=[0.52, 0.7, 0.62]),
 dict(id="desert", name="Desert", surface="sand", sub="sand", base=29, amp=4, tree=None, tree_density=0, flora=["dry_bush"], flora_density=.012, mobs=["burrow_rabbit"], fog=[0.9, 0.82, 0.62]),
 dict(id="mountain", name="Mountain", surface="stone", sub="stone", base=44, amp=30, tree="pine", tree_density=.012, flora=["dry_bush"], flora_density=.01, mobs=["woolly_sheep", "stone_turtle", "timber_bear", "dusk_wolf"], fog=[0.72, 0.82, 0.92]),
]
VILL = [dict(id="farmer_m", model="models/villagers/villager_man_farmer_m_rigged.glb", name="Farmer"), dict(id="smith_m", model="models/villagers/villager_man_smith_m_rigged.glb", name="Smith"),
        dict(id="weaver_f", model="models/villagers/villager_woman_weaver_f_rigged.glb", name="Weaver"), dict(id="healer_f", model="models/villagers/villager_woman_healer_f_rigged.glb", name="Healer")]
for n, o in (("blocks", blocks), ("items", items), ("mobs", mobs), ("biomes", BIOMES), ("villagers", VILL)): json.dump(o, open(D / f"{n}.json", "w"), indent=1)
json.dump(dict(crafting=R, smelting=smelting, compost=compost), open(D / "recipes.json", "w"), indent=1)
print(f"blocks={len(blocks)} items={len(items)} mobs={len(mobs)} recipes={len(R)} smelting={len(smelting)}")
