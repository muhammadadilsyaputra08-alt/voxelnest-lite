#!/usr/bin/env python3
"""Sintesis SFX/ambient prosedural (PRD §11.3 butuh audio; paket aset v03 tidak menyertakan audio). 22.05 kHz mono 16-bit WAV, deterministik."""
import wave, numpy as np
from pathlib import Path
SR = 22050; OUT = Path(__file__).resolve().parent.parent / "assets/audio"; OUT.mkdir(parents=True, exist_ok=True)
rng = np.random.default_rng(1337)
t_ = lambda d: np.arange(int(SR * d)) / SR
def env(n, a=.005, r=.1):
    e = np.ones(n); na = max(1, int(a * SR)); nr = max(1, int(r * SR)); e[:na] = np.linspace(0, 1, na); e[-nr:] *= np.linspace(1, 0, nr)[:min(nr, n)]; return e
def noise(d): return rng.uniform(-1, 1, int(SR * d))
def lp(x, k):
    k = max(1, int(k)); return np.convolve(x, np.ones(k) / k, mode="same")
def hp(x, k): return x - lp(x, k)
def sine(f, d, vib=0, vf=6):
    t = t_(d); ff = f * (1 + vib * np.sin(2 * np.pi * vf * t)) if np.isscalar(f) else f; ph = 2 * np.pi * np.cumsum(ff) / SR if not np.isscalar(ff) else 2 * np.pi * ff * t; return np.sin(ph)
def sweep(f0, f1, d): f = np.linspace(f0, f1, int(SR * d)); return np.sin(2 * np.pi * np.cumsum(f) / SR)
def square(f, d): return np.sign(np.sin(2 * np.pi * f * t_(d)))
def save(n, x, g=.7):
    x = np.asarray(x, float); x = x / (np.max(np.abs(x)) + 1e-9) * g
    with wave.open(str(OUT / f"{n}.wav"), "wb") as w: w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR); w.writeframes((x * 32767).astype(np.int16).tobytes())
# --- material: (lowpass kernel, durasi, tonal freq)
MAT = {"stone": (3, .16, 180), "dirt": (7, .14, 0), "grass": (5, .14, 0), "sand": (2, .2, 0), "wood": (6, .15, 260), "gravel": (2, .22, 0), "snow": (9, .16, 0),
       "glass": (1, .2, 2400), "leaves": (4, .12, 0), "metal": (2, .22, 1400), "crystal": (1, .3, 1800), "water": (10, .3, 0)}
for m, (k, d, f) in MAT.items():
    n = noise(d); x = lp(n, k) * env(len(n), .002, d * .8)
    if f: x = x * .6 + .5 * sine(f, d) * np.exp(-t_(d) * (18 if m != "crystal" else 6))
    save(f"dig_{m}", x); save(f"step_{m}", lp(noise(.09), k + 2) * env(int(SR * .09), .002, .07) * .5 + 0 * x[:int(SR * .09)], .35)
    save(f"place_{m}", lp(noise(d * .8), k + 1) * env(int(SR * d * .8), .002, d * .6) + (.4 * sine(f * .8 or 120, d * .8) * np.exp(-t_(d * .8) * 25) if f else 0))
save("splash", lp(noise(.5), 6) * env(int(SR * .5), .01, .4)); save("ui_click", sine(900, .05) * env(int(SR * .05), .001, .04), .5)
save("craft", sum(sine(f, .12) * env(int(SR * .12), .002, .1) for f in (520, 780, 1040)) / 3, .5)
save("pickup", sweep(500, 1100, .09) * env(int(SR * .09), .001, .05), .45)
save("eat", lp(noise(.45), 3) * (1 + np.sin(t_(.45) * 60)) * env(int(SR * .45), .01, .2), .6); save("drink", lp(noise(.5), 12) * (1 + np.sin(t_(.5) * 30)) * env(int(SR * .5), .02, .3), .5)
save("hurt_player", sweep(320, 140, .22) * env(int(SR * .22), .002, .18) + .3 * lp(noise(.22), 2) * env(int(SR * .22), .001, .2))
save("death_player", sweep(300, 70, .8) * env(int(SR * .8), .002, .7), .8); save("door_open", sweep(160, 260, .25) * env(int(SR * .25), .01, .15) + .3 * lp(noise(.25), 5) * env(int(SR * .25), .01, .15))
save("door_close", sweep(240, 110, .18) * env(int(SR * .18), .002, .12) + .5 * lp(noise(.1), 4).repeat(1)[:int(SR * .18)].tolist().__len__() * 0 if False else sweep(240, 110, .18) * env(int(SR * .18), .002, .12))
save("bow_shot", lp(noise(.18), 3) * env(int(SR * .18), .001, .15) + .5 * sweep(500, 150, .18)); save("arrow_hit", lp(noise(.1), 4) * env(int(SR * .1), .001, .08), .6)
save("furnace_loop", lp(noise(2), 8) * (0.5 + 0.5 * rng.uniform(0, 1, SR * 2)) * .4, .3)
# ---- blok khusus
save("echo_ping", sum(sine(f, .9) * np.exp(-t_(.9) * 4) for f in (440, 660)) , .6); save("chime", sum(sine(f, 1.2) * np.exp(-t_(1.2) * 3.5) * (0.6 + .4 * np.sin(i)) for i, f in enumerate((1318, 1568, 1760, 2093))), .5)
save("pulse_hum", sine(110, .8) * np.exp(-t_(.8) * 3) + .4 * sine(220, .8) * np.exp(-t_(.8) * 5), .6); save("memory_note", sum(sine(f, .7) * np.exp(-t_(.7) * 5) for f in (523, 659, 784)), .55)
# ---- mob (idle, hurt)
def voice(name, f0, f1, d, rough=0, form=0, vib=0):
    t = t_(d); f = np.linspace(f0, f1, len(t)) * (1 + vib * np.sin(2 * np.pi * 7 * t)); x = np.sin(2 * np.pi * np.cumsum(f) / SR) + .4 * np.sin(4 * np.pi * np.cumsum(f) / SR)
    x = x + rough * lp(noise(d), 3); x = x * env(len(t), .02, d * .5); return x
V = dict(deer=(420, 300, .35, .05), cluck=(900, 700, .18, .3), sheep=(380, 330, .55, .1), rabbit=(1200, 900, .12, .0), duck=(520, 380, .22, .35), bear=(110, 70, .7, .8), wolf=(300, 520, .9, .1),
         bee=(240, 250, .4, .35), bat=(3800, 2600, .12, 0), turtle=(160, 120, .3, .5), hollow=(90, 60, 1.0, .9), crawler=(700, 1500, .25, .6), bone=(500, 480, .2, .9), stalker=(1500, 400, .5, .6),
         slime=(180, 90, .3, .5), howler=(160, 420, 1.4, .3))
for k, (a, b, d, r) in V.items():
    vib = .02 if k in ("bee", "wolf", "howler") else 0
    save(f"{k}_idle", voice(k, a, b, d, r, vib=vib), .55); save(f"{k}_hurt", voice(k, a * 1.25, b * .7, d * .6, r + .2), .7)
save("howler_call", voice("h", 180, 560, 2.0, .25, vib=.03) * 1.0, .8); save("bear_roar", voice("b", 140, 60, 1.0, 1.0), .9)
# ---- ambient (loop mulus)
def loop(x): n = int(SR * .15); x = x.copy(); x[:n] *= np.linspace(0, 1, n); x[-n:] *= np.linspace(1, 0, n); return x
w = lp(noise(8), 40) * (.6 + .4 * np.sin(t_(8) * 2 * np.pi / 8 * 2)); save("amb_wind", loop(w), .35)
b = np.zeros(int(SR * 8))
for s in sorted(rng.uniform(.2, 7.5, 9)):
    f0 = rng.uniform(2200, 3600); d = rng.uniform(.08, .18); seg = sweep(f0, f0 * rng.uniform(.8, 1.3), d) * env(int(SR * d), .005, .08); i = int(s * SR); b[i:i + len(seg)] += seg
save("amb_forest", loop(b + .15 * w), .35)
c = np.zeros(int(SR * 8)); t = np.arange(len(c)) / SR
for fc in (4200, 4650):
    c += np.sin(2 * np.pi * fc * t) * (np.sin(2 * np.pi * 22 * t) > .6) * (np.sin(2 * np.pi * .9 * t + fc) > -.2) * .3
save("amb_night", loop(c), .3)
cv = np.zeros(int(SR * 8))
for s in (1.3, 4.8):
    d = .25; seg = sweep(1500, 600, d) * np.exp(-t_(d) * 12); i = int(s * SR); cv[i:i + len(seg)] += seg
save("amb_cave", loop(cv + .1 * lp(noise(8), 60)), .4)
print(len(list(OUT.glob("*.wav"))), "wav,", round(sum(p.stat().st_size for p in OUT.glob("*.wav")) / 1e6, 2), "MB")
