"""A strike with a gun: the swing, and what it meets."""
from npcs import breath
from synth import Bench


def swing(seed):
    """Cloth and air. The gun is there 0.13 seconds after it begins."""
    b = Bench(0.32, seed)
    for low, high, g in ((260, 850, 1.0), (850, 2400, 0.45)):
        b.add(0, breath(b, b.vary(0.23), low, high, 0.55), g)
    return b.add(0.015, b.rattle(0.09, 1300, 5200, 4), 0.10).y


def body(seed):
    """Heavy and dull, with what is in the gun shaken by it."""
    b = Bench(0.5, seed)
    b.add(0, b.thump(b.vary(170), 66, 0.030), 0.60).add(0, b.burst(200, 1300, 0.030), 1.3)
    b.add(0.010, b.crunch(0.08, 400, 2200, 40, 0.004, 0.03, 0.005), 0.55)
    return b.add(0.006, b.rattle(0.07, 1100, 5400, 4), 0.22).drive(1.4).y


def armour(seed):
    """A gun on a plate: hard, but with a body behind it, so it does not ring."""
    b = Bench(0.55, seed)
    b.add(0, b.clack(b.vary(950), 0.026, 0.9, 0.7), 1.0).add(0, b.thump(b.vary(210), 90, 0.022), 0.45)
    return b.add(0.002, b.burst(300, 1900, 0.020), 0.8).add(0.001, b.metal(480, 3000, 0.028, 26), 0.5).hall(0.18, 0.10).y


def wall(seed):
    """A gun on concrete, and the crumbs that fall."""
    b = Bench(0.7, seed)
    b.add(0, b.clack(b.vary(1500), 0.026, 0.7, 0.8), 1.0).add(0, b.thump(b.vary(240), 110, 0.020), 0.5)
    b.add(0.004, b.rattle(0.09, 1200, 6400, 6), 0.22)
    return b.add(0.05, b.crunch(0.28, 900, 5200, 26, 0.01, 0.10, 0.003), 0.16).hall(0.28, 0.14).y


# How each is made, how many there are of it, and how loud. The rest is as loud as what an enemy does with its hands.
SOUNDS = {"swing": (swing, 3, 0.34), "body": (body, 4, 0.72), "armour": (armour, 3, 0.70), "wall": (wall, 3, 0.62)}
