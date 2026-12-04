#!/usr/bin/env python3
"""Aset UI/HUD tambahan (Style DNA: pixel art, nearest, ramp 5 tingkat, outline selektif). Deterministik."""
import math, random
from pathlib import Path
from PIL import Image, ImageDraw
ROOT = Path(__file__).resolve().parent.parent; U = ROOT / "assets/ui"; U.mkdir(parents=True, exist_ok=True)
INK = (30, 24, 40, 255); DK = (58, 52, 76, 255); MD = (96, 90, 120, 255); LT = (150, 146, 176, 255); HI = (206, 204, 226, 255)
WOOD = [(70, 46, 28, 255), (104, 70, 40, 255), (140, 98, 56, 255), (176, 130, 76, 255), (212, 168, 104, 255)]
def save(im, n, scale=1): (im.resize((im.width * scale, im.height * scale), Image.NEAREST) if scale > 1 else im).save(U / n)
def frame(w, h, fill, border, hi=None, lo=None, r=0):
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0)); d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w - 1, h - 1], fill=border); d.rectangle([1, 1, w - 2, h - 2], fill=fill)
    if hi: d.line([(1, 1), (w - 2, 1)], fill=hi); d.line([(1, 1), (1, h - 2)], fill=hi)
    if lo: d.line([(1, h - 2), (w - 2, h - 2)], fill=lo); d.line([(w - 2, 1), (w - 2, h - 2)], fill=lo)
    return im
# panel & slot & tombol (9-slice, border 4 px asli → ×2)
save(frame(24, 24, (62, 56, 84, 235), INK, (96, 90, 120, 255), (40, 34, 58, 255)), "panel.png", 2)
save(frame(18, 18, (36, 32, 50, 230), INK, (24, 20, 34, 255), (70, 64, 92, 255)), "slot.png", 2)
save(frame(18, 18, (60, 54, 84, 200), (250, 220, 120, 255), (255, 240, 170, 255), (210, 170, 70, 255)), "slot_sel.png", 2)
save(frame(18, 18, (96, 90, 120, 255), INK, HI, DK), "button.png", 2); save(frame(18, 18, (70, 64, 92, 255), INK, DK, LT), "button_down.png", 2)
save(frame(18, 18, (120, 104, 60, 255), INK, (200, 180, 110, 255), (80, 64, 30, 255)), "button_accent.png", 2)
# joystick
def circle(sz, fill, edge, ring=3):
    im = Image.new("RGBA", (sz, sz), (0, 0, 0, 0)); d = ImageDraw.Draw(im)
    d.ellipse([0, 0, sz - 1, sz - 1], fill=edge); d.ellipse([ring, ring, sz - 1 - ring, sz - 1 - ring], fill=fill); return im
save(circle(64, (40, 36, 60, 110), (200, 200, 230, 150), 2), "joy_base.png", 2); save(circle(32, (190, 186, 220, 190), (255, 255, 255, 220), 2), "joy_knob.png", 2)
# ikon aksi 16x16 (digambar dari primitif) -> x2
def icon(fn, name):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); d = ImageDraw.Draw(im); fn(d); save(im, name, 2)
W = (240, 240, 250, 255); Y = (250, 214, 96, 255); R_ = (232, 70, 80, 255); G = (110, 210, 120, 255); Bl = (110, 170, 240, 255)
icon(lambda d: (d.polygon([(8, 2), (2, 9), (6, 9), (6, 14), (10, 14), (10, 9), (14, 9)], fill=W, outline=INK)), "ic_jump.png")
icon(lambda d: (d.line([(3, 13), (11, 5)], fill=WOOD[3], width=2), d.polygon([(8, 2), (14, 2), (14, 8), (11, 6), (9, 4)], fill=LT, outline=INK)), "ic_mine.png")
icon(lambda d: (d.rectangle([3, 3, 12, 12], fill=WOOD[2], outline=INK), d.rectangle([5, 5, 10, 10], fill=WOOD[3]), d.line([(8, 1), (8, 3)], fill=W)), "ic_place.png")
icon(lambda d: (d.polygon([(2, 6), (14, 6), (8, 13)], fill=W, outline=INK)), "ic_sneak.png")
icon(lambda d: (d.rectangle([2, 5, 13, 13], fill=WOOD[2], outline=INK), d.rectangle([5, 2, 10, 5], outline=INK), d.rectangle([6, 8, 9, 10], fill=Y)), "ic_inventory.png")
icon(lambda d: (d.rectangle([2, 5, 13, 12], fill=MD, outline=INK), d.ellipse([5, 6, 10, 11], fill=Bl, outline=INK), d.rectangle([4, 3, 7, 5], fill=LT)), "ic_camera.png")
icon(lambda d: (d.rectangle([4, 3, 6, 12], fill=W, outline=INK), d.rectangle([9, 3, 11, 12], fill=W, outline=INK)), "ic_pause.png")
icon(lambda d: (d.polygon([(8, 2), (14, 8), (10, 8), (10, 13), (6, 13), (6, 8), (2, 8)], fill=Bl, outline=INK)), "ic_fly.png")
icon(lambda d: (d.line([(3, 13), (13, 3)], fill=W, width=2), d.line([(3, 13), (5, 11)], fill=Y, width=2), d.line([(2, 14), (4, 12)], fill=WOOD[3], width=1)), "ic_attack.png")
icon(lambda d: (d.rectangle([4, 7, 11, 13], fill=(230, 190, 150, 255), outline=INK), d.rectangle([5, 3, 6, 7], fill=(230, 190, 150, 255), outline=INK), d.rectangle([8, 3, 9, 7], fill=(230, 190, 150, 255), outline=INK)), "ic_use.png")
icon(lambda d: (d.line([(3, 3), (13, 13)], fill=R_, width=3), d.line([(13, 3), (3, 13)], fill=R_, width=3)), "ic_close.png")
icon(lambda d: (d.ellipse([3, 3, 12, 12], fill=Y, outline=INK), d.line([(8, 1), (8, 3)], fill=Y), d.line([(8, 12), (8, 14)], fill=Y)), "ic_sun.png")
icon(lambda d: (d.ellipse([3, 3, 12, 12], fill=LT, outline=INK), d.ellipse([6, 3, 14, 11], fill=(0, 0, 0, 0))), "ic_moon.png")
# status: heart / hunger / bubble / armor (9x9 -> x3)
HEART = ["..XX.XX..", ".XXXXXXX.", "XXXXXXXXX", "XXXXXXXXX", ".XXXXXXX.", "..XXXXX..", "...XXX...", "....X....", "........."]
MEAT = ["...XXXX..", "..XXXXXX.", ".XXXXXXX.", ".XXXXXXX.", "..XXXXX..", "...XXX...", "..XX.....", ".XX......", "XX......."]
BUB = ["..XXXXX..", ".X.....X.", "X.XX....X", "X.X.....X", "X.......X", "X.......X", ".X.....X.", "..XXXXX..", "........."]
ARM = ["..XXXXX..", ".XXXXXXX.", "XXXXXXXXX", "XXXXXXXXX", "XXXXXXXXX", ".XXXXXXX.", "..XXXXX..", "...XXX...", "........."]
def glyph(g, col, edge, mode):
    im = Image.new("RGBA", (9, 9), (0, 0, 0, 0)); px = im.load()
    for y, row in enumerate(g):
        for x, c in enumerate(row):
            if c != "X": continue
            on = mode == "full" or (mode == "half" and x < 5)
            px[x, y] = col if on else (50, 44, 62, 255)
    # outline selektif
    out = im.copy(); o = out.load()
    for y in range(9):
        for x in range(9):
            if px[x, y][3] == 0 and any(0 <= x + dx < 9 and 0 <= y + dy < 9 and px[x + dx, y + dy][3] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))): o[x, y] = edge
    return out
for nm, g, c in (("heart", HEART, (226, 58, 76, 255)), ("hunger", MEAT, (214, 140, 70, 255)), ("armor", ARM, (170, 178, 200, 255))):
    for m in ("full", "half", "empty"): save(glyph(g, c, INK, m), f"{nm}_{m}.png", 3)
save(glyph(BUB, (150, 210, 255, 255), INK, "full"), "bubble.png", 3)
# crosshair
ch = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); d = ImageDraw.Draw(ch)
for a in ((7, 2, 8, 6), (7, 9, 8, 13), (2, 7, 6, 8), (9, 7, 13, 8)): d.rectangle(a, fill=(255, 255, 255, 220))
save(ch, "crosshair.png", 2)
# bar progres + flame
bar = Image.new("RGBA", (8, 8), (0, 0, 0, 0)); ImageDraw.Draw(bar).rectangle([0, 0, 7, 7], fill=(250, 214, 96, 255)); save(bar, "bar_fill.png", 2)
fl = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); d = ImageDraw.Draw(fl); d.polygon([(8, 1), (13, 8), (12, 14), (4, 14), (3, 8)], fill=(240, 120, 40, 255), outline=INK); d.polygon([(8, 6), (10, 10), (9, 13), (7, 13), (6, 10)], fill=Y); save(fl, "ic_flame.png", 2)
ar = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); d = ImageDraw.Draw(ar); d.polygon([(2, 6), (9, 6), (9, 2), (14, 8), (9, 14), (9, 10), (2, 10)], fill=W, outline=INK); save(ar, "ic_arrow.png", 2)
# damage vignette
vg = Image.new("RGBA", (64, 64), (0, 0, 0, 0)); px = vg.load()
for y in range(64):
    for x in range(64):
        dd = math.hypot(x - 31.5, y - 31.5) / 45; px[x, y] = (200, 20, 30, int(max(0, min(1, (dd - .55) / .45)) * 190))
save(vg, "vignette.png")
# langit: matahari & bulan (32x32, nearest)
sun = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); d = ImageDraw.Draw(sun); d.rectangle([3, 3, 12, 12], fill=(255, 230, 120, 255)); d.rectangle([5, 5, 10, 10], fill=(255, 250, 200, 255)); save(sun, "sky_sun.png", 2)
moon = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); d = ImageDraw.Draw(moon); d.rectangle([3, 3, 12, 12], fill=(206, 214, 236, 255)); d.rectangle([5, 5, 7, 7], fill=(160, 170, 200, 255)); d.rectangle([9, 8, 10, 10], fill=(160, 170, 200, 255)); save(moon, "sky_moon.png", 2)
# ikon launcher Android (dari ikon blok grass yang ada, ditempel di atas latar langit)
src = Image.open(ROOT / "assets/textures/icons_atlas.png"); import json
idx = json.load(open(ROOT / "data/atlas_icons.json"))["index"]["blk_grass_block"]; cell = src.crop(((idx % 16) * 32, (idx // 16) * 32, (idx % 16) * 32 + 32, (idx // 16) * 32 + 32))
for dpi, sz in (("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)):
    bg = Image.new("RGBA", (32, 32), (108, 170, 232, 255)); px = bg.load()
    for y in range(32):
        for x in range(32): px[x, y] = (int(108 + y * 2.4), int(170 + y * 1.4), 232 - y * 2, 255)
    bg.alpha_composite(cell.resize((24, 24), Image.NEAREST), (4, 5))
    p = ROOT / f"android/res/mipmap-{dpi}"; p.mkdir(parents=True, exist_ok=True); bg.resize((sz, sz), Image.NEAREST).save(p / "ic_launcher.png")
print("UI assets OK:", len(list(U.glob('*.png'))))
