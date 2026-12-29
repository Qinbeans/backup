"""make.py PACK: the elite raider. A raider in black with a scarf and bands around the arms, all
white with red stripes, which one sees at night too, and on his back a rucksack with a roll and a tall antenna, so that one knows him from afar. His eyes glow red.

He is built like the raider and moves like him, and can wear all that a raider can: which of it he
has, and which scarf, is up to elite_raider_*.json."""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

spec = importlib.util.spec_from_file_location("raider", Path(__file__).parent.parent / "raider/make.py")
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
b, ink, pick, rounded, Part = r.b, r.ink, r.pick, r.rounded, r.Part
b.rng = np.random.default_rng(17)

BLACK = [ink(30, 31, 36), ink(25, 26, 30), ink(37, 38, 43), ink(28, 29, 34)]
DUST = [ink(48, 46, 44), ink(20, 20, 22)]
BOOTS = [ink(24, 23, 22), ink(32, 30, 28)]
RED = [ink(168, 30, 26), ink(148, 24, 22), ink(186, 40, 32)]
WHITE = [ink(236, 232, 220), ink(224, 219, 206), ink(246, 243, 233)]
# Another scarf for each gun, so that one knows it before one sees it. The white one is for the Mk7.
SCARVES = {
    "scarf_blue": [ink(40, 92, 190), ink(34, 82, 174), ink(50, 104, 204)],
    "scarf_yellow": [ink(228, 178, 40), ink(212, 162, 32), ink(240, 192, 56)],
    "scarf_green": [ink(52, 150, 70), ink(44, 136, 60), ink(62, 164, 82)],
    "scarf_orange": [ink(224, 104, 28), ink(206, 92, 22), ink(238, 118, 40)],
}
# These are the colours of the things as they lie on their tiles.
OLIVE, WEB = [ink(92, 96, 66), ink(85, 89, 60), ink(99, 103, 72)], [ink(72, 76, 46), ink(65, 69, 40)]
BAG, SEAM = [ink(84, 92, 60), ink(77, 85, 54), ink(91, 99, 66)], ink(52, 60, 28)
ROLL = [ink(66, 70, 52), ink(59, 63, 46)]
DARK, STEEL = ink(26, 28, 28), ink(120, 122, 118)


def recoloured(part):
    """In his own clothes instead of those of a raider."""
    for old, new in ((b.SUIT, BLACK), (b.GRIME, DUST), (b.BOOT, BOOTS)):
        for i, color in enumerate(old):
            part.cells[part.cells == color] = new[i % len(new)]


def band(part):
    """Around the upper arm."""
    for z in range(39, 46):
        row = part.cells[:, :, z - part.low[2]]
        row[row > 0] = [pick(RED if z == 42 else WHITE) for _ in range((row > 0).sum())]


def assault_carrier(x, y, z):
    """Soft all around, with plates over it, four pouches in front and straps over the shoulders."""
    side = abs(x + 0.5)
    if not rounded(x, y, 0, 0, 6.2, 3.95):
        if 31 <= z < 37 and 6 <= y < 8 and side < 6 and int(x + 6) % 3:
            return DARK if z == 35 else pick(WEB if z > 35 else OLIVE)
        if 32 <= z < 47 and (4 <= y < 6 or -6 <= y < -4) and side < 6 - max(0, z - 42) * 0.5:
            return pick(WEB) if z in (39, 42) and side < 5 else pick(OLIVE)
        if 31 <= z < 42 and rounded(x, y, 0, 0, 7.9, 5.4):
            return pick(WEB) if z in (33, 38) else pick(OLIVE)
    if 46 <= z < 49 and 2.4 < side < 5.4 and -5 <= y < 5 and not (z < 48 and abs(y + 0.5) < 4):
        return DARK if y == 3 else pick(WEB)
    return 0


def rucksack(x, y, z):
    """Wider than his back, up to over the shoulders, with the roll on top."""
    side = abs(x + 0.5)
    if x == 6 and y == -9 and 54 <= z < 76:
        return STEEL if z == 75 else DARK                             # the antenna of his radio
    if 54 <= z < 59 and np.hypot(y + 8.5, z - 56) < 2.8 and side < 10:
        return DARK if 5 < side < 6.5 else pick(ROLL)
    if 30 <= z < 54 and -12 <= y < -6 and (side / 8) ** 5 + (abs(z - 41.5) / 12.5) ** 5 <= 1:
        lid = z > 48
        return SEAM if z == 48 or lid and side > 6.5 or y == -12 and abs(side - 4.5) < 0.6 else pick(BAG)
    if 32 <= z < 42 and side < 5 and -14 <= y < -12:
        return SEAM if z in (38, 41) else pick(BAG)
    if 31 <= z < 42 and 8 <= side < 10 and -11 <= y < -7:
        return SEAM if z > 39 else pick(BAG)
    return 0


def scarf(x, y, z, plain=WHITE, stripe=RED):
    """Thick around the neck, with an end that hangs down in front."""
    side = abs(x + 0.5)
    if 47 <= z < 51 and rounded(x, y, 0, 0, 5.4 - (z - 47) * 0.4, 5.6 - (z - 47) * 0.4, 2.5):
        if rounded(x, y, 0, 0, 2.6, 2.6, 2):
            return 0
        return pick(stripe if (x + 2 * z) % 7 == 0 else plain)
    if 37 <= z < 48 and -5 <= x < -1 - (z < 39) and 6 <= y < 8:
        return pick(stripe if z in (38, 41) else plain)
    return 0


parts = r.parts
for part in parts:
    if part.name == "head":
        # Before the lenses and the slit of the helmet. The game shows red lights there.
        part.points = {"eye_left": (-1.9, 7.4, 55.0), "eye_right": (1.9, 7.4, 55.0)}
    if part.name == "torso" or part.name.startswith(("arm_", "forearm_", "leg_", "shin_")):
        recoloured(part)
    if part.name.startswith("arm_"):
        band(part)
parts += [
    Part("assault_carrier", (-9, -7, 30), (9, 9, 50), (0, 0, 31), "torso").fill(assault_carrier),
    Part("rucksack", (-11, -15, 29), (11, -5, 77), (0, -6, 31), "torso").fill(rucksack),
    Part("scarf", (-7, -7, 36), (7, 9, 52), (0, 0, 47), "torso").fill(scarf),
]
for name, color in SCARVES.items():
    own = lambda x, y, z, color=color: scarf(x, y, z, color, WHITE)
    parts.append(Part(name, (-7, -7, 36), (7, 9, 52), (0, 0, 47), "torso").fill(own))

if __name__ == "__main__":
    out = Path(sys.argv[1]) / "npcs/elite_raider"
    out.mkdir(parents=True, exist_ok=True)
    b.vox(out / "elite_raider.vox", [p.cells for p in parts])
    rig = b.rig(parts)
    for one in rig:
        one["model"] = one["model"].replace("bandit.vox", "elite_raider.vox")
    clips = dict(stand=r.stand, walk=r.walk, run=r.run, startled=r.startled, wind_up=r.aim, swing=r.swing, aim=r.aim,
                 shoot=r.shoot, hurt=r.hurt, die=b.die)
    (out / "elite_raider.rig.json").write_text(json.dumps({"name": "Elite raider", "parts": rig, "clips": clips}, default=float))
    print({p.name: int((p.cells > 0).sum()) for p in parts}, len(b.PALETTE), "colours")
