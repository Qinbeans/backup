"""Boots on the floors that there are."""
from synth import Bench

# heel, sole: how loud, and how long they take to fade. grit: how much is under the boot. weight: the low knock.
# water: how much splashes. plate: how the floor itself answers: loudness, pitches, how long, how many tones.
FLOOR = {
    "concrete": dict(low=755, high=1800, heel=0.024, sole=0.35, fade=0.077, grit=0.39, grains=163, weight=0.08, plate=(0.0, 300, 900, 0.02, 10), hall=(0.16, 0.11, 2200)),
    "metal": dict(low=980, high=1800, heel=0.022, sole=0.35, fade=0.053, grit=0.36, grains=150, weight=0.26, plate=(0.51, 900, 3620, 0.125, 44), hall=(0.26, 0.17, 3200)),
    "grating": dict(low=1200, high=2600, heel=0.016, sole=0.40, fade=0.045, grit=0.14, grains=120, weight=0.16, plate=(0.72, 520, 5200, 0.21, 58), hall=(0.30, 0.22, 3600)),
    "tile": dict(low=1500, high=4200, heel=0.012, sole=0.30, fade=0.042, grit=0.30, grains=90, weight=0.22, plate=(0.10, 1900, 5200, 0.016, 18), hall=(0.30, 0.20, 4200)),
    "wet": dict(low=520, high=1700, heel=0.030, sole=0.42, fade=0.080, grit=0.10, grains=130, weight=0.14, plate=(0.0, 300, 900, 0.02, 10), hall=(0.18, 0.13, 2400), water=0.85),
    "wood": dict(low=150, high=2070, heel=0.012, sole=0.37, fade=0.038, grit=1.16, grains=150, weight=0.59, plate=(0.24, 174, 348, 0.057, 26), hall=(0.12, 0.08, 1800)),
    # Outdoors, where nothing answers: soil below needles, long grass, loose stones, and a stream over them.
    "earth": dict(low=210, high=1250, heel=0.036, sole=0.60, fade=0.075, grit=0.70, grains=190, weight=0.34, plate=(0.0, 300, 900, 0.02, 10), hall=(0.03, 0.05, 1600)),
    "grass": dict(low=900, high=3400, heel=0.045, sole=0.62, fade=0.100, grit=0.55, grains=340, weight=0.42, plate=(0.0, 300, 900, 0.02, 10), hall=(0.03, 0.05, 2200)),
    "gravel": dict(low=1100, high=4600, heel=0.034, sole=0.75, fade=0.095, grit=1.30, grains=95, weight=0.30, plate=(0.05, 2300, 6200, 0.007, 30), hall=(0.04, 0.05, 3000)),
    "water": dict(low=600, high=2400, heel=0.050, sole=0.35, fade=0.120, grit=0.20, grains=260, weight=0.08, plate=(0.0, 300, 900, 0.02, 10), hall=(0.04, 0.05, 3000), water=2.4),
}


def splash(b, at, loud):
    """What is pushed aside at once, and the drops that fall back."""
    b.add(at, b.burst(420, 2900, 0.045, 0.006), loud * 0.55).add(at + 0.02, b.burst(1800, 6500, 0.07, 0.02), loud * 0.22)
    for _ in range(b.rng.integers(5, 9)):
        pitch = b.rng.uniform(700, 2100)
        b.add(at + b.rng.uniform(0.03, 0.20), b.thump(pitch, pitch * 1.5, 0.007, 0.01), loud * b.rng.uniform(0.05, 0.16))


def step(floor, seed, run=False, f=None):
    f = f or FLOOR[floor]
    b = Bench(0.7, seed)
    hard = 1.3 if run else 1.0
    roll = b.vary(0.060 if run else 0.105, 0.15)                               # from the heel to the sole
    low, high = b.vary(f["low"], 0.12), b.vary(f["high"], 0.12)
    b.add(0, b.crunch(0.30, low, high, f["grains"], 0.005, f["heel"]), hard).add(0.002, b.thump(b.vary(130), 80, 0.016), f["weight"] * hard)
    b.add(roll, b.crunch(0.36, low * 1.15, high * 1.1, f["grains"], 0.012, f["fade"]), f["sole"] * hard).add(roll, b.thump(b.vary(105), 75, 0.012), f["weight"] * 0.4)
    b.add(0.03, b.crunch(0.40, low * 1.6, min(high * 1.7, 11000), f["grains"] // 3, 0.03, 0.12, 0.0022), f["grit"])
    loud, deep, top, last, tones = f["plate"]
    if loud:
        b.add(0.001, b.metal(b.vary(deep, 0.08), top, last, tones, 0.4), loud * hard).add(roll, b.metal(b.vary(deep, 0.08) * 1.1, top, last * 0.7, tones, 0.4), loud * 0.55)
    if f.get("water"):
        splash(b, 0.004, f["water"] * hard)
        splash(b, roll + 0.01, f["water"] * 0.7)
    return b.hall(*f["hall"]).drive(1.05).y


def land(floor, seed):
    b = Bench(0.9, seed)
    b.add(0, step(floor, seed + 1, True), 1.0).add(b.vary(0.028), step(floor, seed + 2, True), 0.85).add(0, b.thump(110, 60, 0.035), 0.3)
    return b.add(0.05, b.burst(400, 2600, 0.06, 0.03), 0.16).drive(1.3).y      # and what he carries
