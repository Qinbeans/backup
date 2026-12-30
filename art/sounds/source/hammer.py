"""The Breaker's hammer in the hands of somebody else: so much iron coming round, and what it meets."""
from npcs import breath
from synth import Bench


def draw(seed):
    """Off the shoulder, into both hands."""
    b = Bench(0.7, seed)
    b.add(0, breath(b, 0.30, 240, 1300, 0.5), 0.5).add(0.22, b.clack(420, 0.03, 0.5, 0.5), 0.5)
    return b.add(0.24, b.thump(150, 80, 0.03), 0.5).add(0.25, b.rattle(0.10, 700, 2600, 4), 0.12).y


def swing(seed):
    """It is there 0.13 seconds after this begins, and goes on."""
    b = Bench(0.6, seed)
    for low, high, long, g in ((70, 340, 0.40, 1.5), (300, 1100, 0.30, 0.7), (1100, 2600, 0.18, 0.2)):
        b.add(0, breath(b, b.vary(long), low, high, 0.42), g)
    return b.y


def body(seed):
    b = Bench(0.8, seed)
    b.add(0, b.thump(b.vary(125), 34, 0.09), 1.2).add(0, b.burst(110, 900, 0.045), 1.2)
    b.add(0.008, b.crunch(0.16, 300, 1900, 46, 0.004, 0.05, 0.006), 0.8)
    return b.drive(1.8).hall(0.22, 0.12).y


def armour(seed):
    """A plate gives way under it."""
    b = Bench(1.0, seed)
    b.add(0, b.thump(b.vary(140), 42, 0.07), 1.1).add(0, b.clack(b.vary(560), 0.04, 0.9, 0.7), 0.9)
    b.add(0.001, b.metal(260, 2600, 0.09, 34), 0.6).add(0.004, b.burst(200, 1500, 0.03), 0.8)
    return b.drive(1.6).hall(0.28, 0.14).y


def wall(seed):
    """The floor shakes, and it rains crumbs."""
    b = Bench(1.3, seed)
    b.add(0, b.thump(b.vary(130), 38, 0.08), 1.2).add(0, b.clack(b.vary(900), 0.035, 0.8, 0.8), 0.9)
    b.add(0.001, b.metal(300, 2800, 0.12, 30), 0.35).add(0.003, b.burst(180, 2200, 0.04), 0.7)
    return b.add(0.05, b.crunch(0.6, 600, 4600, 40, 0.01, 0.22, 0.006), 0.35).drive(1.4).hall(0.4, 0.2).y


SOUNDS = {"breakers_hammer": {"draw": (draw, 1, 0.34), "swing": (swing, 3, 0.62), "body": (body, 4, 0.92), "armour": (armour, 3, 0.92), "wall": (wall, 3, 0.86)}}
