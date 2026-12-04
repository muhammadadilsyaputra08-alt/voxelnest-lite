"""Tile tambahan (air, tanaman, retakan, wet plot) mengikuti Style DNA: tile 16x16, ramp 5 tingkat dengan hue-shift,
noise bergerombol, tanpa outline tebal. Deterministik (seed 1337)."""
import random
from PIL import Image

def ramp(base, n=5):
    """ramp bayangan->terang dgn hue-shift: bayangan condong biru-ungu, terang condong kuning."""
    r, g, b = base; out = []
    for i in range(n):
        t = i / (n - 1)
        k = 0.58 + 0.62 * t
        rr, gg, bb = r * k, g * k, b * k
        if t < 0.5: rr *= 0.92 + 0.16 * t; bb = min(255, bb * (1.18 - 0.3 * t) + 8 * (0.5 - t))
        else: rr = min(255, rr * (1 + 0.12 * (t - .5))); gg = min(255, gg * (1 + 0.06 * (t - .5))); bb *= 1 - 0.1 * (t - .5)
        out.append((int(min(255, rr)), int(min(255, gg)), int(min(255, bb))))
    return out

def cluster_noise(rng, cell=3):
    g = {}
    def v(x, y):
        k = (x // cell, y // cell)
        if k not in g: g[k] = rng.random()
        return g[k]
    return v

def water(rng):
    im = Image.new("RGBA", (16, 16)); px = im.load(); R = ramp((52, 120, 200)); nz = cluster_noise(rng, 3)
    for y in range(16):
        for x in range(16):
            i = min(4, int(nz(x + (y // 4) * 2, y) * 3.2) + 1)
            if (x + y * 3) % 11 == 0: i = 4
            c = R[i]; px[x, y] = (*c, 168)
    return im

def crop(kind, stage, rng):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); px = im.load()
    palette = {"wheat": ((84, 150, 52), (214, 184, 84)), "carrot": ((60, 140, 56), (226, 124, 40)), "berry": ((52, 112, 60), (196, 52, 84))}[kind]
    G = ramp(palette[0]); Y = ramp(palette[1]); h = [4, 8, 12, 14][stage]
    for x in range(2, 16, 3 if kind != "berry" else 2):
        hh = h - (x % 3) + (stage == 3 and kind == "wheat") * 0
        for y in range(16 - hh, 16):
            col = G[1 + ((x + y) % 3)] if (stage < 3 or kind == "carrot") else Y[1 + ((x + y) % 3)]
            if kind == "wheat" and stage == 3 and y < 16 - hh + 3: col = Y[3]
            px[x, y] = (*col, 255)
            if x + 1 < 16 and stage >= 1 and (y - x) % 4 == 0: px[x + 1, y] = (*G[2], 255)
    if stage == 3 and kind == "carrot":
        for x in (4, 9, 13): px[x, 13] = (*Y[3], 255); px[x, 14] = (*Y[2], 255)
    if stage == 3 and kind == "berry":
        for (x, y) in [(4, 8), (9, 6), (12, 10), (7, 11), (5, 12)]: px[x, y] = (*Y[3], 255); px[x, y + 1] = (*Y[1], 255)
    return im

def crack(i, rng):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0)); px = im.load(); r = random.Random(77)
    pts = set(); x, y = 8, 8
    for _ in range(3 + i * 7):
        pts.add((x, y)); x = max(0, min(15, x + r.choice((-1, 0, 1)))); y = max(0, min(15, y + r.choice((-1, 0, 1))))
        if r.random() < .15: x, y = r.choice(list(pts))
    for p in pts: px[p] = (20, 14, 30, 150 + min(100, i * 12))
    return im

def make_extra_tiles(base, meta, items_atlas, items_meta, names):
    rng = random.Random(1337); out = {}
    for n in names:
        if n == "water": out[n] = water(rng)
        elif n == "garden_plot_wet":
            t = meta["tiles"]["garden_plot_top"]; im = base.crop((t["x"], t["y"], t["x"] + 16, t["y"] + 16)); px = im.load()
            for y in range(16):
                for x in range(16):
                    r, g, b, a = px[x, y]; px[x, y] = (int(r * .68), int(g * .72), int(b * .85), a)
            out[n] = im
        elif n.split("_")[0] in ("wheat", "carrot", "berry") and n[-1].isdigit(): out[n] = crop(n.split("_")[0], int(n[-1]), rng)
        elif n in ("oak_sapling", "pine_sapling"):
            t = items_meta["tiles"][n]; out[n] = items_atlas.crop((t["x"], t["y"], t["x"] + 16, t["y"] + 16))
        elif n.startswith("crack_"): out[n] = crack(int(n[6:]), rng)
    return out
