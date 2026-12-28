"""What the four rifles sound like. They share their magazine and most of their insides, so most of it differs only a little."""
from guns import MANY, ONCE, cloth, optic
from synth import Bench

# As in guns.py. ring: of the muzzle, after the shot. spring: the long one in the stock, that sings a little.
SHOT = {
    "novacain": dict(crack=1.25, mid=(430, 2100), decay=0.052, low=(170, 56), body=0.085, top=9000, tail=(0.62, 0.24), ring=0.0, spring=0.10),
    "giselle": dict(crack=1.40, mid=(520, 2500), decay=0.050, low=(160, 54), body=0.080, top=11000, tail=(0.66, 0.24), ring=0.22, spring=0.06),
    "mk4": dict(crack=1.50, mid=(560, 2700), decay=0.047, low=(175, 60), body=0.075, top=12000, tail=(0.62, 0.23), ring=0.0, spring=0.20),
    "mk16": dict(crack=1.35, mid=(450, 2200), decay=0.056, low=(150, 50), body=0.095, top=10000, tail=(0.74, 0.27), ring=0.0, spring=0.24),
}
# How high its parts sound: the block that the NovaCain is cut from is the deadest, the old Mk16 rattles.
PITCH = {"novacain": 0.88, "giselle": 0.95, "mk4": 1.05, "mk16": 1.0}
LOOSE = {"novacain": 0.04, "giselle": 0.05, "mk4": 0.12, "mk16": 0.18}


def fire(gun, seed, last=False):
    s, p = SHOT[gun], PITCH[gun]
    b = Bench(1.8, seed)
    d = b.vary(s["decay"])
    b.add(0, b.burst(3000, 16000, 0.0034, 0.00005), 1.5 * s["crack"])          # the bullet is faster than the sound of it
    b.add(0.0012, b.burst(s["mid"][0], s["mid"][1], d * 1.6, 0.0002), 2.4)     # the blast
    b.add(0.001, b.burst(900, s["top"], d * 0.7, 0.0002), 1.1)
    b.add(0.005, b.burst(160, 700, d * 3.0, 0.002), 0.75)
    b.add(0, b.thump(*s["low"], b.vary(s["body"])), 0.55)
    b.drive(2.8)
    b.add(b.vary(0.020, 0.08), b.clack(1350 * p, 0.014), 0.32)                  # the bolt goes back into the stock
    if last:
        b.add(b.vary(0.050, 0.08), b.clack(980 * p, 0.020, 0.6), 0.55)          # and is caught there
    else:
        b.add(b.vary(0.052, 0.08), b.clack(1120 * p, 0.016), 0.40)
    b.add(0.030, b.metal(700, 2400, 0.10, 9), 0.25 * s["spring"]).add(0.012, b.metal(3800, 9000, 0.12, 6), 0.3 * s["ring"])
    b.hall(*s["tail"])
    return b.drive(1.4).y


def dry_fire(gun, seed):
    """A hammer in a hollow of aluminium, and the pull before it: the Giselle's is hardly there."""
    b, p = Bench(0.35, seed), PITCH[gun]
    pull = {"novacain": 0.28, "giselle": 0.14, "mk4": 0.32, "mk16": 0.45}[gun]
    b.add(0, b.clack(1650 * p, 0.007, 0.2), pull).add(0.024, b.clack(1750 * p, 0.012, 0.4), 1.0)
    return b.add(0.027, b.metal(1500 * p, 6000, 0.028), 0.22).add(0.034, b.rattle(0.050, 1900, 8000, 7), LOOSE[gun]).y


def trigger(gun, seed):
    b, p = Bench(0.2, seed), PITCH[gun] * (1.2 if gun == "giselle" else 1.0)
    return b.add(0, b.clack(2300 * p, 0.005, 0.15), 1.0).add(0.010, b.clack(2900 * p, 0.004, 0.05), 0.35).y


def slide_back(gun, seed):
    """The charging handle, all the way."""
    b, p = Bench(0.45, seed), PITCH[gun]
    b.add(0, b.clack(2100 * p, 0.007, 0.15), 0.45).add(0.012, b.scrape(0.115, 1900, 9800, 130, 0.2), 0.44)
    b.add(0.060, b.metal(600, 2000, 0.09, 9), SHOT[gun]["spring"] * 0.4)
    return b.add(0.124, b.clack(1050 * p, 0.024, 0.7), 1.0).add(0.128, b.rattle(0.070, 1900, 8000, 7), LOOSE[gun]).y


def slide_forward(gun, seed):
    """The bolt strips a round and locks: two hits so close that they are one."""
    b, p = Bench(0.45, seed), PITCH[gun]
    b.add(0, b.clack(2200 * p, 0.006, 0.15), 0.3).add(0.004, b.scrape(0.040, 2100, 11000, 180, 0.2), 0.40)
    b.add(0.028, b.metal(2400, 8500, 0.010), 0.22).add(0.046, b.clack(1020 * p, 0.026, 0.9), 1.0).add(0.056, b.clack(1500 * p, 0.012, 0.3), 0.6)
    return b.add(0.050, b.metal(1100 * p, 6500, 0.050), 0.34).add(0.060, b.rattle(0.060, 1900, 8000, 7), LOOSE[gun]).y


def magazine_out(gun, seed):
    """Thin aluminium."""
    b, p = Bench(0.5, seed), PITCH[gun]
    b.add(0, b.clack(2300 * p, 0.007, 0.15), 0.75).add(0.026, b.scrape(0.170, 1500, 7600, 85, 0.15), 0.40)
    return b.add(0.040, b.metal(1700, 6500, 0.030), 0.3).add(0.196, b.clack(1250 * p, 0.012, 0.3, 0.6), 0.34).y


def magazine_in(gun, seed):
    b, p = Bench(0.5, seed), PITCH[gun]
    if gun != "novacain":                                                      # it finds the wide mouth of that one by itself
        b.add(0, b.clack(1050 * p, 0.009, 0.3, 0.55), 0.42)
    b.add(0.020, b.scrape(0.105, 1400, 7200, 90, 0.3), 0.42).add(0.122, b.clack(860 * p, 0.018, 0.9, 0.62), 1.0)
    return b.add(0.128, b.clack(2500 * p, 0.009, 0.1), 0.62).add(0.130, b.metal(1600, 6500, 0.030), 0.24).y


def selector(gun, seed):
    b, p = Bench(0.2, seed), PITCH[gun]
    return b.add(0, b.scrape(0.014, 3300, 12000, 200, 0.2), 0.18).add(0.013, b.clack(2700 * p, 0.007, 0.15), 1.0).add(0.016, b.metal(2600, 8000, 0.012), 0.22).y


def draw(gun, seed):
    b, p = cloth(Bench(0.6, seed)), PITCH[gun]
    b.add(0.150, b.clack(1250 * p, 0.014, 0.4), 0.55).add(0.205, b.clack(1700 * p, 0.009, 0.2), 0.30)
    return b.add(0.160, b.rattle(0.080, 1500, 6500, 7), LOOSE[gun]).y


def look_over(gun, seed):
    b, p = Bench(0.6, seed), PITCH[gun]
    b.add(0, b.burst(400, 2400, 0.070, 0.05), 0.5)
    for at in (0.05, 0.13, 0.24):
        b.add(b.vary(at, 0.2), b.clack(b.vary(1500 * p, 0.15), 0.010, 0.25), b.vary(0.45, 0.4)).add(b.vary(at + 0.01, 0.2), b.rattle(0.040, 1700, 7000, 7), LOOSE[gun])
    return b.y


OWN = {
    "optic": (optic, ONCE), "fire": (fire, MANY), "fire_last": (lambda gun, seed: fire(gun, seed, True), ONCE), "dry_fire": (dry_fire, ONCE), "trigger": (trigger, ONCE),
    "draw": (draw, ONCE), "look_over": (look_over, ONCE), "slide_back": (slide_back, ONCE), "slide_forward": (slide_forward, ONCE),
    "magazine_out": (magazine_out, ONCE), "magazine_in": (magazine_in, ONCE), "selector": (selector, ONCE)}
SOUNDS = {gun: OWN for gun in SHOT}
