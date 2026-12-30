"""The launchers. Their shots are no cracks: a hollow thump out of a wide barrel, and for the C11 a hard one."""
from guns import cloth, optic
from synth import Bench

# How high the metal of each sounds.
PITCH = {"mkgl": 0.80, "mn40gl": 1.05, "c11": 0.62}


def fire(gun, seed):
    b, heavy = Bench(1.5, seed), gun == "c11"
    if heavy:
        b.add(0, b.burst(700, 9000, 0.012, 0.0002), 1.0).add(0, b.thump(b.vary(190), 52, 0.085, 0.022), 1.6)
        b.add(0.004, b.burst(70, 900, 0.110), 1.1).add(0.030, b.burst(300, 3200, 0.16, 0.02), 0.25)
        b.hall(0.40, 0.22, 1900).drive(2.4)
        return b.add(0.075, b.clack(560, 0.040, 1.1), 0.22).add(0.150, b.clack(640, 0.030, 1.0), 0.18).y
    p = b.vary(1.0 if gun == "mkgl" else 1.14, 0.03)
    # The cork out of a large bottle: short, round, and with the length of the barrel in it.
    b.add(0, b.burst(500, 5200, 0.006, 0.0003), 0.55).add(0, b.thump(260 * p, 96 * p, 0.060, 0.016), 1.5)
    b.add(0.002, b.thump(410 * p, 215 * p, 0.045, 0.02), 0.7).add(0.004, b.burst(110, 1100, 0.055), 0.8)
    b.hall(0.26, 0.14, 1500).drive(1.8)
    if gun == "mkgl":                                                          # the drum goes on to the next
        b.add(0.085, b.clack(1100, 0.016, 0.7), 0.20).add(0.120, b.clack(900, 0.022, 0.9), 0.26)
    return b.y


def shell_in(gun, seed):
    """A fat case slides into its chamber. The drum clicks on, or the barrel is swung shut."""
    b, p = Bench(0.55, seed), PITCH[gun]
    b.add(0, b.scrape(0.110, 500, 3600, 46, 0.4), 0.50).add(0.060, b.metal(700 * p, 3600, 0.035, 14), 0.20)
    return b.add(b.vary(0.128), b.clack(860 * p, 0.026, 1.1, 0.6), 1.0).add(0.175, b.clack(1700 * p, 0.014, 0.4), 0.55).y


def dry_fire(gun, seed):
    b, p = Bench(0.35, seed), PITCH[gun]
    return b.add(0, b.clack(1500 * p, 0.008, 0.3), 0.30).add(0.030, b.clack(1050 * p, 0.028, 0.9), 1.0).add(0.034, b.metal(1000 * p, 4200, 0.05), 0.26).y


def trigger(gun, seed):
    b, p = Bench(0.2, seed), PITCH[gun]
    return b.add(0, b.clack(1700 * p, 0.008, 0.25), 1.0).add(0.014, b.clack(2200 * p, 0.005, 0.1), 0.35).y


def selector(gun, seed):
    b, p = Bench(0.2, seed), PITCH[gun]
    return b.add(0, b.scrape(0.020, 2600, 9000, 180, 0.2), 0.2).add(0.018, b.clack(1900 * p, 0.012, 0.4), 1.0).y


def draw(gun, seed):
    b, p = cloth(Bench(0.7, seed)), PITCH[gun]
    return b.add(0.170, b.clack(720 * p, 0.022, 0.8), 0.60).add(0.250, b.clack(950 * p, 0.014, 0.4), 0.34).y


def look_over(gun, seed):
    b, p = Bench(0.7, seed), PITCH[gun]
    b.add(0, b.burst(300, 2000, 0.080, 0.05), 0.5)
    for at in (0.06, 0.17, 0.30):
        b.add(b.vary(at, 0.2), b.clack(b.vary(900 * p, 0.15), 0.015, 0.5), b.vary(0.45, 0.4))
    return b.y


def magazine_out(gun, seed):
    b = Bench(0.6, seed)
    b.add(0, b.clack(1300, 0.014, 0.5), 0.70).add(0.040, b.scrape(0.220, 600, 4200, 50, 0.2), 0.45)
    return b.add(0.270, b.clack(560, 0.028, 1.0, 0.55), 0.45).y


def magazine_in(gun, seed):
    """A drum as heavy as a brick is hooked in and turned home."""
    b = Bench(0.6, seed)
    b.add(0, b.clack(520, 0.020, 0.8, 0.5), 0.45).add(0.024, b.scrape(0.110, 600, 4200, 60, 0.3), 0.46)
    return b.add(0.132, b.clack(430, 0.040, 1.3, 0.6), 1.0).add(0.142, b.clack(1350, 0.014, 0.3), 0.55).y


def slide_back(gun, seed):
    b = Bench(0.5, seed)
    b.add(0, b.clack(980, 0.012, 0.4), 0.45).add(0.014, b.scrape(0.140, 900, 5600, 70), 0.52)
    return b.add(0.150, b.clack(520, 0.040, 1.1), 1.0).add(0.155, b.metal(620, 3800, 0.060), 0.28).y


def slide_forward(gun, seed):
    b = Bench(0.6, seed)
    b.add(0, b.clack(1200, 0.010, 0.3), 0.3).add(0.008, b.scrape(0.070, 1000, 6400, 100, 0.2), 0.46)
    return b.add(0.050, b.clack(430, 0.055, 1.3), 1.0).add(0.056, b.metal(480, 3400, 0.080), 0.36).y


BY_HAND = {
    "fire": (fire, 4), "shell_in": (shell_in, 3), "dry_fire": (dry_fire, 1), "trigger": (trigger, 1), "selector": (selector, 1),
    "draw": (draw, 1), "look_over": (look_over, 1), "optic": (optic, 1)}
SOUNDS = {
    "mkgl": BY_HAND, "mn40gl": BY_HAND,
    "c11": {name: made for name, made in BY_HAND.items() if name != "shell_in"} | {
        "magazine_out": (magazine_out, 1), "magazine_in": (magazine_in, 1), "slide_back": (slide_back, 1), "slide_forward": (slide_forward, 1)}}
