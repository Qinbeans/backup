"""Parts for one gun each, where the real ones do not swap, and what some guns need before another part goes on. They are
drawn like those in `../smg9_parts`: x to the right with 0 in its middle, y towards the muzzle, z up, 2.5 mm a voxel."""
import struct
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path[:0] = [str(HERE.parent / "smg9_parts"), str(HERE.parent / "tube_guns"), str(HERE.parent / "shotgun_parts")]
from make import *
import bernard

COPPER, COPPER_LIGHT = ink("#8a4a30"), ink("#b8694a")
SILVER, SILVER_DARK = ink("#6f7278"), ink("#4b4e54")
BROWN, BROWN_DARK = ink("#3d3129"), ink("#2b221c")
OLIVE, OLIVE_DARK, OLIVE_LIGHT = ink("#4c5138"), ink("#383c29"), ink("#646a4b")
TURN = np.arctan2(Z - 52, X + 0.0)

# Triggers. What is above `z` 30 is in the gun.

# Two pads with a gap between them, and the block that the bolt pushes above.
dtt_ar15 = Part("dtt_ar15", "trigger", TRIGGER)
dtt_ar15.put(box(2, (40, 46), (28, 30)), STEEL).put(box(2, (43, 45), (21, 30)), GOLD_DARK)
dtt_ar15.put(box(2, (45, 47), (21, 24)), GOLD).put(box(2, (45, 47), (25, 28)), GOLD)
dtt_ar15.paint((Y > 46) & (Z < 28), GOLD_LIGHT).paint((Y < 41), GROOVE)

# Of black plastic like the pistol's own, with a golden blade in its middle.
dtt_g9 = Part("dtt_g9", "trigger", TRIGGER)
dtt_g9.put(box(2, (42, 46), (20, 30)), PART).put(box(2, (44, 47), (20, 23)), PART).put(box(2, (40, 43), (27, 30)), GOLD_DARK)
dtt_g9.put(box(1, (45, 48), (21, 28)), GOLD).paint((abs(X) < 1) & (Y > 46) & (Z > 24), GOLD_LIGHT)

# A skeleton of bare steel, long and straight.
dtt_smg9 = Part("dtt_smg9", "trigger", TRIGGER)
dtt_smg9.put(box(2, (42, 47), (19, 30)), SILVER).put(box(3, (43, 45), (22, 24)) | box(3, (43, 45), (26, 28)), 0)
dtt_smg9.paint((Y > 46), ink("#a5a9b0")).paint((Z < 20), RED).put(box(2.5, (39, 43), (28, 30)), STEEL)

# No trigger of its own: the usual one, between the two cams that work on another bolt.
dtt_hyna = Part("dtt_hyna", "trigger", TRIGGER)
dtt_hyna.put(box(1.6, (43, 45), (22, 30)), PART).put(box(1.6, (44, 47), (20, 23)), PART)
dtt_hyna.put(box(3, (39, 47), (27, 30)) & (abs(X) > 1), COPPER).paint((abs(X) > 1) & (Y > 45), COPPER_LIGHT)

giselle_trigger_smg9 = Part("giselle_trigger_smg9", "trigger", TRIGGER)
giselle_trigger_smg9.put(box(2, (42, 45), (20, 30)), PART).put(box(2, (44, 46), (20, 22)), PART).paint((Y > 44), TAN_LIGHT)
giselle_trigger_smg9.put(box(2, (40, 44), (28, 30)), TAN)

# Grips for what is after an AK: straighter, with a block at the top that one long screw goes through.
hoagie_grip_saba = Part("hoagie_grip_saba", "grip", GRIP)
skinny_grip_saba = Part("skinny_grip_saba", "grip", GRIP)
for z in range(-8, 31):
    t = (z + 8) / 38
    back, front = round(2 + 9 * t), round(21 + 8 * t)
    row = (Z > z) & (Z < z + 1)
    fingers = 1.4 * np.cos((z - 14.5) / 9 * 2 * np.pi) if -7 < z < 18 else 0
    hoagie_grip_saba.put((abs(X) < 5) & (Y > back - 1) & (Y < front + round(fingers)) & row, BROWN)
    hoagie_grip_saba.put((abs(X) < (6 if -4 < z < 20 else 5)) & (Y > back + 2) & (Y < front - 4) & row, BROWN)
    skinny_grip_saba.put((abs(X) < 4) & (Y > back + 1) & (Y < front - 1) & row, OLIVE)
    skinny_grip_saba.put((abs(X) < 5) & (Y > back + 4) & (Y < front - 5) & row, OLIVE_DARK)
grain = ((X - 0.5) + (Y - 0.5) * 2 + (Z - 0.5) * 3) % 5 < 1
hoagie_grip_saba.paint((Z > -5) & (Z < 20) & grain, BROWN_DARK).paint((Z < -6) | (Z > 26), PART)
skinny_grip_saba.paint((abs(X) > 4) & (((Z - 0.5) % 5) < 1) & (Z > -4) & (Z < 22), OLIVE_LIGHT).paint((Z < -6) | (Z > 27), PART)
for p in (hoagie_grip_saba, skinny_grip_saba):
    p.put(cross(1.4, (-6, 6), 21, 24) & (abs(X) > 3), STEEL)

# The end of the receiver, with a rail across it from top to bottom. What clamps on goes further back.
rear_rail = Part("rear_rail", "adapter", STOCK, stock=(0, -9, 48))
rear_rail.put(box(7, (-6, 0), (38, 60)), PART).put((abs(X) > 5) & ((Z > 58) | (Z < 40)) & (Y < 0), 0)
rear_rail.put(box(4, (-9, -6), (40, 58)), SILVER_DARK).put(box(4, (-9, -8), (40, 58)) & (((Z - 0.5) % 4) < 2), 0)
rear_rail.put(box(3, (-7, -6), (40, 58)), SILVER_DARK).paint((Y > -2) & (abs(X) > 6), STEEL)

# Stocks for the Saba, whose receiver ends from `z` 40 to 58 here.
SABA_STOCK = (0, 0, 48)
tapioca_stock = Part("tapioca_stock", "stock", SABA_STOCK)
tapioca_stock.put(box(6, (-7, 0), (40, 58)), PART).put(tube(4.6, (-62, -6), 49), SILVER_DARK)
for y in range(-58, -10, 8):                                          # six holes that it stops at
    tapioca_stock.put((abs(X) < 1.6) & (Y > y) & (Y < y + 3) & (Z < 46), 0)
tapioca_stock.put(tube(6.6, (-74, -36), 49), TAN).put(box(5, (-74, -38), (50, 57)), TAN)
tapioca_stock.put((abs(X) < 4) & (Y > -74) & (Y < -36) & (Z < 47) & (Z > 16) & (Z > 45 + (Y + 36) * 0.95), TAN)
tapioca_stock.put((abs(X) < 5) & (Y > -68) & (Y < -56) & (Z < 41) & (Z > 28) & (Z > 48 + (Y + 40) * 0.95), 0)
tapioca_stock.put(box(5, (-79, -74), (13, 57)), RUBBER).paint((Y < -74) & (((Z - 0.5) % 4) < 1), GROOVE)
tapioca_stock.put(box(2.5, (-46, -38), (38, 43)), TAN_DARK).paint((abs(X) > 4) & (Z > 53) & (Z < 54) & (Y > -74) & (Y < -36), TAN_DARK)

strikefarce_stock = Part("strikefarce_stock", "stock", SABA_STOCK)
strikefarce_stock.put(box(6, (-8, 0), (40, 58)), PART).put(box(4, (-88, -7), (41, 53)), POLY)
strikefarce_stock.put((abs(X) < 4) & (Y > -88) & (Y < -30) & (Z < 42) & (Z > 8) & (Z > 41 + (Y + 30) * 0.62), POLY)
strikefarce_stock.put((abs(X) < 5) & (Y > -78) & (Y < -50) & (Z < 38) & (Z > 20) & (Z > 47 + (Y + 30) * 0.62), 0)
strikefarce_stock.put(box(5, (-72, -26), (55, 64)), POLY_DARK).put((abs(X) > 3.9) & (Z > 62.5) & (Y < -26), 0)          # for the cheek
for y in (-62, -36):
    strikefarce_stock.put(box(1.6, (y - 2, y + 2), (52, 56)), STEEL)
strikefarce_stock.put(box(5, (-94, -88), (6, 56)), RED_DARK).paint((Y < -88) & (((Z - 0.5) % 4) < 1), GROOVE)
strikefarce_stock.paint((abs(X) > 3) & (Z > 46) & (Z < 48) & (Y < -12) & (Y > -84), POLY_DARK).paint((abs(X) > 3) & (Z > 52) & (Z < 53), EDGE)
strikefarce_stock.put(cross(2.6, (-6, 6), -20, 47) & (abs(X) > 3), STEEL)

# Chokes with threads at the other end, for the adapter of the ADD: longer, and knurled where one turns them.
CHOKE = (0, 212, 52)
choke_artist_add = Part("choke_artist_add", "choke", CHOKE, exit=(0, 232, 52))
choke_artist_add.put(tube(3.6, (208, 214), 52), SILVER).put(tube(4.8, (214, 232), 52), ink("#27406b"))
choke_artist_add.paint((Y > 226) & (Y < 230) & (np.sin(12 * TURN) > 0.1), GROOVE).paint((Y > 216) & (Y < 218), ink("#5b7bb0"))
choke_artist_add.put(tube(2, (228, 233), 52), 0).paint(tube(2, (227, 228), 52), GROOVE)

loose_cannon_add = Part("loose_cannon_add", "choke", CHOKE, exit=(0, 226, 52))
loose_cannon_add.put(tube(3.6, (208, 214), 52), SILVER).put(tube(4.8, (214, 220), 52), SILVER_DARK).put(tube(5.6, (220, 226), 52), COPPER)
loose_cannon_add.put(((X ** 2 + (Z - 52) ** 2) < (2.6 + (Y - 218) * 0.26) ** 2) & (Y > 218) & (Y < 227), 0).paint(tube(3, (217, 218), 52), GROOVE)
loose_cannon_add.paint((np.sin(12 * TURN) > 0.1) & (Y > 215) & (Y < 219), GROOVE).paint((Y > 224), COPPER_LIGHT)

# As the gun's own grip is, in rubber with ribs around the front.
bernard_rubber_grip = Part("bernard_rubber_grip", "grip", (0, 3, 12))
cells, low = bernard.PIECES["grip"][0].cells()
at = tuple(slice(a, a + n) for a, n in zip(low - LOW, cells.shape))
bernard_rubber_grip.v[at][cells > 0] = RUBBER
bernard_rubber_grip.paint((((Z - 0.5) % 3) < 1) & (Z < 22), RUBBER_LIGHT).paint((abs(X) > 4) & ((Y + Z) % 4 < 1) & (Z < 24), PART)

# Rails over the receiver of the Bernard, whose top is at `z` 58 there. The ring to look through is ahead of them.


def bernard_rail(name, y, top, color):
    middle = sum(y) // 2
    p = Part(name, "rail", (0, 40, 58), sight=(0, middle, top))
    p.put(box(4, y, (57, top)), color).put(box(4, y, (top - 1, top)) & every(4, 2), 0)
    return p


eww_rail = bernard_rail("eww_rail", (24, 71), 62, STEEL)
eww_rail.paint((Z < 59), PART)
for y in (30, 65):
    eww_rail.paint((X ** 2 + (Y - y) ** 2 < 3) & (Z > 60), GROOVE)
eww_rail.put(box(2, (24, 71), (59, 62)), 0)          # a channel for the gun's own sights
aimless_rail = bernard_rail("aimless_rail", (4, 72), 66, SILVER_DARK)
aimless_rail.put(box(2, (3, 73), (59, 64)), 0).paint((abs(X) > 3) & (Z > 61) & (Z < 62), GOLD)
for y in (14, 28, 42, 56):
    aimless_rail.put(cross(2.4, (-6, 6), y + 2, 61), 0)

# And two for the Saba, in its own heights: 86 is the top of its cover, and its sides are 7 wide.
SABA_RAIL = (0, 46, 86)
hind_leg_rail = Part("hind_leg_rail", "rail", SABA_RAIL, sight=(0, 52, 89))
hind_leg_rail.put((abs(X) < 6) & (Y > 0) & (Y < 95) & (Z > 73 + np.minimum(Y, 24) * 0.5) & (Z < 75.5 + np.minimum(Y, 24) * 0.5), PART)
hind_leg_rail.put(box(4, (24, 95), (85, 89)), PART).put(box(4, (24, 95), (88, 89)) & every(4, 2), 0).paint((Z > 85) & (Z < 86), EDGE)
hind_leg_rail.put(box(2, (24, 95), (86, 89)), 0)       # a channel for the gun's own sights
hind_leg_rail.put(box(2, (-3, 4), (72, 78)), STEEL)                   # it turns up on this

side_saddle_mount = Part("side_saddle_mount", "rail", SABA_RAIL, sight=(0, 52, 97))
side_saddle_mount.put(block((-11, -9), (40, 78), (62, 72)), SILVER_DARK).put(block((-11, -9), (46, 72), (72, 93)), SILVER_DARK)
side_saddle_mount.put(block((-11, -8), (52, 66), (75, 84)), 0)
# High enough to look through below it: the line over the gun's own sights is at 91.
side_saddle_mount.put(block((-11, 4), (30, 88), (93, 95)), SILVER_DARK).put(box(4, (30, 88), (95, 97)), PART)
side_saddle_mount.put(box(4, (30, 88), (96, 97)) & every(4, 2), 0)
side_saddle_mount.put(cross(3, (-13, -11), 59, 67), STEEL).put(block((-13, -11), (59, 74), (66, 68)), STEEL)              # its lever


def zebra_slide(pack):
    """The slide of the G9 with a flat cut into its top, and stripes down its sides."""
    data, at, models = (Path(pack) / "weapons/g9/g9.vox").read_bytes(), 20, []
    while at < len(data):
        kind, size, inner = struct.unpack("<4sII", data[at:at + 12])
        body = data[at + 12:at + 12 + size]
        at += 12 + size + inner
        if kind == b"SIZE":
            shape = struct.unpack("<III", body)
        if kind == b"XYZI":
            cells = np.frombuffer(body[4:], np.uint8).reshape(-1, 4)
            models.append((shape, cells))
        if kind == b"RGBA":
            colors = body
    shape, cells = models[1]
    # Its corner is there in these coordinates, so that its middle is at 0.
    corner = np.array([-(shape[0] // 2), 0, 0])
    p = Part("zebra_slide", "slide", (0, 0, 0), sight=(0, 14, 9))
    for number in np.unique(cells[:, 3]):
        x, y, z = (cells[cells[:, 3] == number][:, :3].astype(int) + corner - LOW).T
        p.v[x, y, z] = ink("#" + colors[4 * (number - 1):4 * number - 1].hex())
    p.paint((abs(X) > 4) & (Z > 1) & (((Y - 0.5) + (Z - 0.5)) % 8 < 3) & ((Y < 22) | (Y > 48)), SILVER)
    p.put((Y > 4) & (Y < 25) & (Z > 9), 0).paint((Y > 4) & (Y < 25) & (Z > 8), GROOVE)
    for y in (8, 21):
        p.paint((X ** 2 + (Y - y) ** 2 < 3) & (Z > 8) & (Z < 9), STEEL)
    return p


PARTS = [dtt_ar15, dtt_g9, dtt_smg9, dtt_hyna, giselle_trigger_smg9, hoagie_grip_saba, skinny_grip_saba, rear_rail, tapioca_stock,
         strikefarce_stock, choke_artist_add, loose_cannon_add, bernard_rubber_grip, eww_rail, aimless_rail, hind_leg_rail,
         side_saddle_mount]
