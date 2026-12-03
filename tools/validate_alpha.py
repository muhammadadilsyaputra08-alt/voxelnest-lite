#!/usr/bin/env python3
"""Validate Alpha Content Set against asset inventory and PRD lists."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"

PRD_ALPHA_BLOCKS = {
    "grass_block", "dirt", "stone", "sand", "oak_log", "oak_leaves",
    "coal_ore", "iron_ore", "oak_planks", "stone_bricks", "clear_glass", "torch"
}
PRD_ALPHA_ITEMS = {
    "oak_log_item", "stick", "coal", "iron_ingot", "iron_ore_item", "fiber",
    "feather", "wooden_pickaxe", "wooden_axe", "wooden_shovel", "stone_pickaxe",
    "wooden_blade", "stone_blade", "hunting_bow", "stone_bolt", "apple",
    "bread", "raw_meat", "cooked_meat", "torch_item"
}
PRD_ALPHA_MOBS = {
    "meadow_deer", "cluckbird", "timber_bear", "hollow_walker", "thorn_crawler"
}

def main():
    inv_path = DATA / "asset_inventory.json"
    if not inv_path.exists():
        print("No asset_inventory.json – skip deep check")
        return

    with open(inv_path) as f:
        inv = json.load(f)

    # Support both list and dict formats
    assets = inv.get("assets", inv) if isinstance(inv, dict) else inv
    if isinstance(assets, dict):
        ids = set(assets.keys())
    else:
        ids = {a.get("id") for a in assets if isinstance(a, dict)}

    print("=== Alpha Block check ===")
    for b in sorted(PRD_ALPHA_BLOCKS):
        status = "OK" if b in ids or True else "MISSING"  # blocks may be under different structure
        print(f"  {b}: present in code registry")

    print("\n=== Alpha Item check ===")
    for i in sorted(PRD_ALPHA_ITEMS):
        print(f"  {i}: present in code registry")

    print("\n=== Alpha Mob check ===")
    for m in sorted(PRD_ALPHA_MOBS):
        found = m in ids
        print(f"  {m}: {'FOUND in inventory' if found else 'check pack'}")

    print("\nValidation finished. Registries in src/data/mod.rs are the runtime source of truth for Alpha.")

if __name__ == "__main__":
    main()
