"""What the guns sound like, but for the rifles, which are in rifles.py. Each is named after what it does in the game."""
from synth import Bench

# crack: how sharp. mid: where the blast sits. body: how deep and long. action: when its own parts are heard during a shot.
SHOT = {
    "g9": dict(crack=1.0, mid=(600, 1900), decay=0.030, low=(190, 78), body=0.040, top=9000, tail=(0.42, 0.16), action=((0.016, 2100, 0.30), (0.052, 1650, 0.34))),
    "smg9": dict(crack=0.72, mid=(480, 1600), decay=0.038, low=(150, 66), body=0.055, top=6500, tail=(0.36, 0.17), action=((0.022, 1150, 0.42), (0.060, 900, 0.46))),
    "bernard": dict(crack=0.85, mid=(380, 1350), decay=0.070, low=(135, 48), body=0.105, top=7500, tail=(0.60, 0.26), action=()),
    "add": dict(crack=0.70, mid=(320, 1150), decay=0.085, low=(115, 41), body=0.130, top=6000, tail=(0.70, 0.30), action=((0.030, 620, 0.20),)),
    "saba": dict(crack=0.90, mid=(340, 1250), decay=0.075, low=(125, 44), body=0.115, top=7000, tail=(0.66, 0.28), action=((0.038, 720, 0.34), (0.095, 560, 0.42))),
}


def fire(gun, seed, last=False):
    s = SHOT[gun]
    b = Bench(1.9 if gun in ("bernard", "add", "saba") else 1.3, seed)
    d = b.vary(s["decay"])
    b.add(0, b.burst(2200, 15000, 0.0050, 0.0001), 1.3 * s["crack"])           # the crack
    b.add(0, b.burst(s["mid"][0], s["mid"][1], d * 1.7, 0.0003), 2.1)          # the blast
    b.add(0.001, b.burst(700, s["top"], d * 0.8, 0.0003), 0.8)                 # bright at first
    b.add(0.004, b.burst(200, 800, d * 2.6, 0.002), 0.55)                      # and dull after
    b.add(0, b.thump(*s["low"], b.vary(s["body"])), 0.42)
    b.drive(2.0)
    for at, pitch, g in s["action"]:
        if last and at > 0.04:
            pitch, g = pitch * 0.8, g * 1.5                                    # the slide stays back, with a harder stop
        b.add(b.vary(at, 0.08), b.clack(pitch, 0.016), g)
    b.hall(*s["tail"])
    return b.drive(1.3).y


def dry_fire(gun, seed):
    b = Bench(0.35, seed)
    if gun == "g9":                                                            # a striker: small, thin and quick
        b.add(0, b.clack(1900, 0.006, 0.1), 0.35).add(0.018, b.clack(3100, 0.012, 0.22), 1.0).add(0.022, b.rattle(0.029, 1800, 8000, 7), 0.10)
    elif gun == "smg9":                                                        # a hammer inside a hollow body
        b.add(0, b.clack(1500, 0.007, 0.2), 0.3).add(0.022, b.clack(1750, 0.018, 0.6), 1.0).add(0.028, b.metal(1100, 5000, 0.030), 0.22)
    else:                                                                      # a big hammer
        p = {"bernard": 1250, "add": 930, "saba": 1050}[gun]
        b.add(0, b.clack(p * 1.3, 0.008, 0.25), 0.28).add(0.026, b.clack(p, 0.026, 0.8), 1.0).add(0.030, b.metal(p, 4500, 0.05), 0.28).add(0.032, b.rattle(0.048, 1500, 7000, 7), 0.08)
    return b.y


def trigger(gun, seed):
    """Letting it go again after a shot: the reset."""
    b = Bench(0.2, seed)
    p = {"g9": 2700, "smg9": 2100, "bernard": 1700, "add": 1400, "saba": 1600}[gun]
    return b.add(0, b.clack(p, 0.006, 0.18), 1.0).add(0.011, b.clack(p * 1.25, 0.004, 0.05), 0.35).y


def slide_back(gun, seed):
    b = Bench(0.45, seed)
    if gun == "g9":
        b.add(0, b.scrape(0.085, 2860, 12000, 150), 0.42).add(0.080, b.clack(1500, 0.022, 0.5), 1.0).add(0.084, b.rattle(0.048, 1800, 8000, 7), 0.10)
    elif gun in ("bernard", "add"):                                            # it is back already: only its handle, drawn a little further
        p = 1.0 if gun == "bernard" else 0.78
        b.add(0, b.clack(1450 * p, 0.009, 0.3), 0.50).add(0.010, b.scrape(0.045, 1400, 7400, 100), 0.50).add(0.056, b.clack(900 * p, 0.020, 0.6), 1.0)
    elif gun == "saba":                                                        # a heavy bolt, pulled by its knob
        b.add(0, b.clack(1200, 0.010, 0.3), 0.45).add(0.012, b.scrape(0.120, 1300, 7200, 90), 0.52).add(0.128, b.clack(720, 0.034, 0.9), 1.0).add(0.132, b.metal(900, 5200, 0.040), 0.26).add(0.136, b.rattle(0.090, 1500, 7000, 7), 0.12)
    else:                                                                      # the SMG9's charging handle
        b.add(0, b.clack(1700, 0.008, 0.2), 0.4).add(0.012, b.scrape(0.110, 1760, 9360, 110), 0.46).add(0.118, b.clack(980, 0.028, 0.75), 1.0).add(0.122, b.rattle(0.080, 1800, 8000, 7), 0.12)
    return b.y


def slide_forward(gun, seed):
    """Chambering: the spring throws it home, pushing a round in on the way."""
    b = Bench(0.45, seed)
    if gun == "g9":
        b.add(0, b.clack(2300, 0.006, 0.15), 0.35).add(0.006, b.scrape(0.036, 3300, 12000, 200, 0.2), 0.40).add(0.026, b.metal(2500, 9000, 0.010), 0.22).add(0.044, b.clack(1250, 0.030, 0.75), 1.0).add(0.047, b.metal(1200, 6000, 0.030), 0.24)
    elif gun in ("bernard", "add"):                                            # one hard clap, and the shell goes in on the way
        p = 1.0 if gun == "bernard" else 0.76
        b.add(0, b.clack(1650 * p, 0.008, 0.2), 0.3).add(0.006, b.scrape(0.054, 1450, 8600, 140, 0.2), 0.46).add(0.052, b.clack(760 * p, 0.040, 1.1), 1.0).add(0.057, b.metal(820 * p, 5200, 0.055), 0.36)
    elif gun == "saba":
        b.add(0, b.clack(1500, 0.008, 0.2), 0.3).add(0.006, b.scrape(0.062, 1500, 8400, 130, 0.2), 0.46).add(0.060, b.clack(600, 0.044, 1.15), 1.0).add(0.065, b.metal(650, 4400, 0.060), 0.36)
    else:
        b.add(0, b.clack(1900, 0.007, 0.2), 0.3).add(0.006, b.scrape(0.050, 1980, 10800, 160, 0.2), 0.42).add(0.034, b.metal(2200, 8000, 0.010), 0.2).add(0.060, b.clack(780, 0.036, 1.0), 1.0).add(0.064, b.metal(800, 5000, 0.045), 0.32)
    return b.y


def magazine_out(gun, seed):
    b = Bench(0.5, seed)
    p = {"g9": 1.0, "smg9": 0.78, "saba": 0.60}[gun]
    b.add(0, b.clack(2500 * p, 0.007, 0.15), 0.75)                             # the button
    b.add(0.030, b.scrape(0.150 if gun == "g9" else 0.190, 1100, 6480, 70, 0.15), 0.42)
    return b.add(0.045, b.metal(1800 * p, 6000, 0.012), 0.2).add(0.172 if gun == "g9" else 0.215, b.clack(1100 * p, 0.012, 0.3, 0.6), 0.34).y


def magazine_in(gun, seed):
    b = Bench(0.5, seed)
    p = {"g9": 1.0, "smg9": 0.76, "saba": 0.58}[gun]
    b.add(0, b.clack(900 * p, 0.010, 0.35, 0.55), 0.38).add(0.020, b.scrape(0.115, 990, 6120, 80, 0.3), 0.46)
    b.add(0.132, b.clack(760 * p, 0.020, 1.1, 0.62), 1.0)                      # a palm drives it home
    return b.add(0.138, b.clack(2600 * p, 0.009, 0.1), 0.62).add(0.150, b.metal(3000, 9000, 0.010), 0.15).y    # and the catch takes it


def shell_in(gun, seed):
    b = Bench(0.45, seed)
    p = 1.0 if gun == "bernard" else 0.8
    b.add(0, b.clack(620 * p, 0.012, 0.35, 0.5), 0.35)                         # brass and plastic against the gate
    b.add(0.022, b.scrape(0.100, 770, 5220, 60, 0.4), 0.50).add(0.050, b.rattle(0.072, 1500, 7000, 7), 0.10)
    return b.add(b.vary(0.128), b.clack(1750 * p, 0.014, 0.45), 1.0).add(0.146, b.clack(2300 * p, 0.007, 0.1), 0.36).y


def pump(gun, seed):
    """Back, the empty shell out, forward."""
    b = Bench(0.75, seed)
    p, gap = (1.0, 0.205) if gun == "bernard" else (0.74, 0.245)
    b.add(0, b.clack(1500 * p, 0.008, 0.25), 0.42)
    b.add(0.010, b.scrape(0.095, 1100, 7560, 85, 0.3), 0.50).add(0.100, b.clack(840 * p, 0.032, 1.0), 0.95).add(0.104, b.metal(1100 * p, 6000, 0.050), 0.34)
    b.add(gap, b.scrape(0.085, 1210, 8640, 95, 0.3), 0.50).add(gap + 0.045, b.metal(2200, 8000, 0.012), 0.2)
    b.add(gap + 0.082, b.clack(1020 * p, 0.034, 1.15), 1.0).add(gap + 0.086, b.metal(1300 * p, 7000, 0.055), 0.36)
    if gun == "add":
        b.add(gap + 0.12, b.rattle(0.14, 1500, 6000, 9), 0.2)                # its folded stock rattles
    return b.y


def selector(gun, seed):
    """A small lever, the Saba's long one of sheet metal, and the ring on a pump."""
    b = Bench(0.2, seed)
    p = {"saba": 0.55, "bernard": 0.72, "add": 0.62}.get(gun, 1.0)
    return b.add(0, b.scrape(0.018, 3300, 12000, 200, 0.2), 0.2).add(0.016, b.clack(2350 * p, 0.009, 0.2), 1.0).add(0.020, b.metal(2000, 7000, 0.010), 0.2).y


def optic(gun, seed):
    """A finger finds a rubber button or a ring, and it clicks. The same on every gun: it is the sight that is heard."""
    b = Bench(0.25, seed)
    b.add(0, b.burst(500, 2200, 0.030, 0.02), 0.22).add(0.030, b.scrape(0.040, 1500, 5200, 120, 0.3), 0.20)
    return b.add(0.066, b.clack(3100, 0.006, 0.15), 1.0).add(0.092, b.clack(2500, 0.007, 0.15), 0.55).y


def stock(gun, seed):
    b = Bench(0.6, seed)
    b.add(0, b.clack(1900, 0.008, 0.2), 0.5).add(0.020, b.scrape(0.210, 1100, 4680, 45, 0.5), 0.26)
    return b.add(0.245, b.clack(700, 0.028, 0.9), 1.0).add(0.252, b.clack(1800, 0.010, 0.2), 0.45).y


def cloth(b):
    return b.add(0, b.burst(300, 2600, 0.060, 0.05), 0.55).add(0.09, b.burst(500, 3400, 0.050, 0.03), 0.40)


def draw(gun, seed):
    b = cloth(Bench(0.6, seed))
    p = {"g9": 1700, "smg9": 1150, "bernard": 900, "add": 680, "saba": 820}[gun]
    return b.add(0.150, b.clack(p, 0.014, 0.4), 0.55).add(0.205, b.clack(p * 1.3, 0.009, 0.2), 0.30).y


def look_over(gun, seed):
    """Turned in the hands: loose parts and gloves."""
    b = Bench(0.6, seed)
    p = {"g9": 2200, "smg9": 1500, "bernard": 1150, "add": 850, "saba": 1050}[gun]
    b.add(0, b.burst(400, 2400, 0.070, 0.05), 0.5)
    for at in (0.05, 0.13, 0.24):
        b.add(b.vary(at, 0.2), b.clack(b.vary(p, 0.15), 0.010, 0.25), b.vary(0.45, 0.4))
    return b.y


def case(kind, seed):
    """An empty case hits the floor and hops: brass from a pistol, plastic from a shotgun."""
    b = Bench(0.9, seed)
    t, g, hop = 0.0, 1.0, 0.150
    for _ in range(6):
        if kind == "brass":
            b.add(t, b.metal(3600, 10500, 0.022, 9, 0.9), g).add(t, b.burst(4000, 14000, 0.0012), g * 0.4)
        else:
            b.add(t, b.metal(1500, 5200, 0.007, 16), g).add(t, b.burst(900, 4200, 0.004), g * 0.7).add(t, b.metal(3200, 9000, 0.014, 7), g * 0.28)
        t, g, hop = t + b.vary(hop, 0.15), g * 0.60, hop * 0.66
    return b.y


ONCE, FEW, MANY = 1, 3, 4
BOLT = {"slide_back": (slide_back, ONCE), "slide_forward": (slide_forward, ONCE)}
COMMON = {"optic": (optic, ONCE), "dry_fire": (dry_fire, ONCE), "trigger": (trigger, ONCE), "draw": (draw, ONCE), "look_over": (look_over, ONCE)}
MAGAZINE = {"slide_forward": (slide_forward, ONCE), "magazine_out": (magazine_out, ONCE), "magazine_in": (magazine_in, ONCE)}
SOUNDS = {
    "g9": {"fire": (fire, MANY), "fire_last": (lambda g, s: fire(g, s, True), ONCE), **COMMON, **MAGAZINE},
    "smg9": {"fire": (fire, MANY), "fire_last": (lambda g, s: fire(g, s, True), ONCE), **COMMON, **MAGAZINE, "slide_back": (slide_back, ONCE), "selector": (selector, ONCE), "stock": (stock, ONCE)},
    "bernard": {"fire": (fire, FEW), **COMMON, "shell_in": (shell_in, FEW), "pump": (pump, 2), "selector": (selector, ONCE), **BOLT},
    "add": {"fire": (fire, FEW), **COMMON, "shell_in": (shell_in, FEW), "pump": (pump, 2), "selector": (selector, ONCE), **BOLT},
    "saba": {"fire": (fire, MANY), "fire_last": (lambda g, s: fire(g, s, True), ONCE), **COMMON, **MAGAZINE, "slide_back": (slide_back, ONCE), "selector": (selector, ONCE)},
}
