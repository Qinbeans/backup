"""What else goes on the Bernard and the ADD. Run from this folder: make.py ../../../packs/core

Everything is in the coordinates of the gun that it is drawn on, which are those of `../tube_guns`: x to the right with 0
in its middle, y towards the muzzle with 0 at the rear of the receiver, z up. One voxel is 2.5 mm, and a shell about 17
of them. What stands in for a part of the gun itself is begun from that one."""
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path[:0] = [str(HERE.parent / "smg9_parts"), str(HERE.parent / "tube_guns")]
from make import *
import add
import bernard
import cut

WOOD, WOOD_DARK, WOOD_LIGHT = ink("#6b4526"), ink("#55351c"), ink("#80562f")
CARBON, CARBON_LIGHT = ink("#1d1e21"), ink("#33353a")
SILVER, SILVER_DARK = ink("#6f7278"), ink("#4b4e54")
TURN = np.arctan2(Z - 52, X + 0.0)


def begin(part, gun, piece):
    """As the gun's own piece is, in its colours."""
    cells, low = gun.PIECES[piece][0].cells()
    at = tuple(slice(a, a + n) for a, n in zip(low - LOW, cells.shape))
    for number in np.unique(cells[cells > 0]):
        color = "#" + bytes(gun.whole.colors[4 * (number - 1):4 * number - 1]).hex()
        part.v[at][cells == number] = ink(color)
    return part


# Longer tubes, over the cap of the gun's own. `z` 41 is the middle of both tubes.

def longer_tube(name, start, end, color, r=5.2):
    p = Part(name, "tube", (0, start, 41))
    p.put(tube(r, (start, end), 41), color)
    return p


# The maker's own: steel, with a coupler and a clamp that holds it to the barrel.
bernard_long_tube = longer_tube("bernard_long_tube", 186, 212, ink("#2e3034"))
bernard_long_tube.put(tube(5.9, (186, 192), 41), ink("#3c3f44")).paint(tube(6, (186, 192), 41) & (np.sin(12 * np.arctan2(Z - 41, X + 0.0)) > 0.3), GROOVE)
bernard_long_tube.put(tube(6.2, (196, 201), 41), PART).put(box(3, (196, 201), (44, 49)), PART)
bernard_long_tube.put(tube(5.6, (196, 201), 52), PART).put(tube(4.3, (195, 202), 52), 0)
bernard_long_tube.put(cross(1.3, (-5, 5), 198.5, 47), STEEL)
bernard_long_tube.put(tube(4.4, (212, 214), 41), PART).paint(tube(2, (213, 214), 41), GROOVE)

# Aluminium, turned thin, and further ahead than the barrel.
tony_tube = longer_tube("tony_tube", 186, 230, SILVER_DARK)
tony_tube.put(tube(5.8, (186, 193), 41), SILVER).put(tube(5.8, (224, 231), 41), RED).put(tube(2.2, (229, 232), 41), 0)
for y in range(197, 222, 5):
    tony_tube.paint(tube(6, (y, y + 2), 41), SILVER)
tony_tube.paint(tube(6, (188, 190), 41) | tube(6, (227, 228), 41), GROOVE)

# Woven carbon with a cap of aluminium.
carbon_copy_tube = longer_tube("carbon_copy_tube", 189, 211, CARBON)
carbon_copy_tube.paint(((X - 0.5 + Y - 0.5) % 4 < 2) ^ ((Z - 0.5 + Y - 0.5) % 4 < 2), CARBON_LIGHT)
carbon_copy_tube.put(tube(5.6, (189, 192), 41), SILVER_DARK).put(tube(5.6, (209, 213), 41), SILVER_DARK).put(tube(2, (212, 214), 41), 0)

# The factory's long one, with a ring around the barrel.
add_long_tube = longer_tube("add_long_tube", 189, 225, ink("#2b2d31"))
add_long_tube.put(tube(5.8, (189, 194), 41), ink("#3a3d42"))
add_long_tube.put(tube(6.2, (210, 214), 41), ink("#17181a")).put(tube(3.4, (225, 228), 41), STEEL)
add_long_tube.paint(tube(6, (222, 223), 41), GROOVE)


# What goes on the muzzle. The middle of both barrels is at `z` 52.

bernard_choke_barrel = begin(Part("bernard_choke_barrel", "barrel", (0, 74, 52), exit=(0, 214, 52), choke=(0, 212, 52)), bernard, "barrel")
bernard_choke_barrel.put(tube(4, (201, 214), 52), ink("#191a1c")).put(tube(4.8, (203, 214), 52), ink("#191a1c"))
bernard_choke_barrel.paint((Y > 208) & (Y < 213) & every(2, 1), STEEL).paint((Y > 204) & (Y < 205), GOLD)
bernard_choke_barrel.put(tube(2.6, (211, 215), 52), 0).paint(tube(2.6, (210, 211), 52), GROOVE)

add_choke_adapter = Part("add_choke_adapter", "muzzle", (0, 224, 52), exit=(0, 236, 52), choke=(0, 234, 52))
add_choke_adapter.put(tube(5.5, (217, 236), 52), SILVER_DARK).paint((np.sin(10 * TURN) > 0.3) & (Y > 219) & (Y < 227), GROOVE)
add_choke_adapter.paint((Y > 230) & (Y < 235) & every(2, 1), SILVER).put(tube(3, (233, 237), 52), 0).paint(tube(3, (232, 233), 52), GROOVE)

# Flat like the bill of a duck, so that shot leaves it wider than high.
add_duck_bill = Part("add_duck_bill", "muzzle", (0, 224, 52), exit=(0, 243, 52))
add_duck_bill.put(tube(5.5, (217, 226), 52), PART).paint((np.sin(10 * TURN) > 0.3) & (Y > 218) & (Y < 224), GROOVE)
wide = 5 + (Y - 224) * 0.42
add_duck_bill.put((abs(X) < wide) & (Y > 224) & (Y < 243) & (abs(Z - 52) < 5.6 - (Y - 224) * 0.08), PART)
add_duck_bill.put((abs(X) < wide - 2) & (Y > 229) & (Y < 244) & (abs(Z - 52) < 1.6), 0)
add_duck_bill.paint((Y > 241) & (Y < 243), EDGE).paint((Y > 226) & (Y < 228) & (Z > 55), EDGE)

CHOKE = (0, 212, 52)
choke_artist = Part("choke_artist", "choke", CHOKE, exit=(0, 226, 52))
choke_artist.put(tube(3.6, (208, 214), 52), STEEL).put(tube(5, (214, 226), 52), RED_DARK)
choke_artist.paint((Y > 215) & (Y < 219) & (np.sin(10 * TURN) > 0.2), GROOVE)
for y in (221, 223):
    choke_artist.paint((Y > y) & (Y < y + 1), RED_LIGHT)
choke_artist.put(tube(2, (222, 227), 52), 0).paint(tube(2, (221, 222), 52), GROOVE)

loose_cannon = Part("loose_cannon", "choke", CHOKE, exit=(0, 222, 52))
loose_cannon.put(tube(3.6, (208, 214), 52), STEEL).put(tube(4.8, (214, 218), 52), GOLD_DARK).put(tube(5.4, (218, 222), 52), GOLD)
loose_cannon.put(((X ** 2 + (Z - 52) ** 2) < (2.6 + (Y - 216) * 0.3) ** 2) & (Y > 216) & (Y < 223), 0).paint(tube(3, (215, 216), 52), GROOVE)
loose_cannon.paint((np.sin(8 * TURN) > 0.4) & (Y > 215) & (Y < 218), GROOVE)

# Square, and hanging below the bore, so that one still sees over it. Its neck goes past a longer tube.
silentco_salvage = Part("silentco_salvage", "choke", CHOKE, exit=(0, 294, 52))
silentco_salvage.put(tube(4.4, (208, 234), 52), PART).put(tube(5.2, (214, 219), 52), STEEL).paint((Y > 214) & (Y < 219) & every(2, 1), GROOVE)
can = (abs(X) < 9) & (Z > 36) & (Z < 60) & (abs(X) + abs(Z - 48) < 18.5)
silentco_salvage.put(can & (Y > 232) & (Y < 294), POLY).paint((Z > 59) | (Z < 37), EDGE)
for i in range(5):                                                    # it is as long as one wants: a stack of these
    y = 232 + 12 * i
    silentco_salvage.paint((Y > y) & (Y < y + 1), GROOVE).paint((Y > y + 1) & (Y < y + 2), EDGE)
silentco_salvage.put((Y > 292) & (Y < 294) & (abs(X) < 7) & (Z > 38) & (Z < 58) & (abs(X) + abs(Z - 48) > 14), PART)
for x in (-6.5, 6.5):                                                 # the rods that hold it together, flush with the front
    for z in (39.5, 56.5):
        silentco_salvage.paint(tube(1.3, (293, 294), z, x), STEEL)
silentco_salvage.put(tube(3, (286, 296), 52), 0).paint(tube(3, (285, 286), 52), GROOVE)
silentco_salvage.paint((abs(X) > 8) & (Y > 262) & (Y < 274) & (Z > 45) & (Z < 50), TAN)


# Pumps with slots. Their undersides have a rail, and everything on them goes back and forth with them.

def slots(p, y, z, much, color):
    """Long ones on both sides, dark and as deep as a voxel."""
    for start in range(*y, much):
        end = min(start + much - 4, y[1])
        p.put((abs(X) > 8) & (Y > start) & (Y < end) & (abs(Z - z) < 2), 0)
        p.paint((abs(X) > 7) & (abs(X) < 8) & (Y > start) & (Y < end) & (abs(Z - z) < 2), color)


def rail(p, y, z, w=4):
    p.put(box(w, y, (z, z + 2)), PART).put(box(w, y, (z, z + 1)) & every(4, 2), 0)


tony_slots = Part("tony_slots", "pump", (0, 137, 33), left=(-9, 146, 40), right=(9, 154, 40), under=(0, 140, 31), support=(0, 146, 31))
tony_slots.put(box(9, (104, 176), (33, 48)) & (abs(X) + abs(Z - 40.5) < 14.5), ink("#26272a"))
tony_slots.put(box(8, (104, 176), (45, 48)), ink("#26272a")).put(tube(5.2, (100, 180), 41), 0).put(box(4.2, (100, 180), (46, 50)), 0)
slots(tony_slots, (108, 174), 40.5, 17, GROOVE)
rail(tony_slots, (108, 172), 31)
tony_slots.paint((Y < 106) | (Y > 174), ink("#1b1c1e")).paint((abs(X) > 7) & (Z > 45) & (Z < 46), EDGE)
tony_slots.paint((abs(X) > 7) & (Z > 34) & (Z < 36) & every(6, 3), ink("#1b1c1e"))

swiss_pump = begin(Part("swiss_pump", "pump", (0, 126, 34), left=(-9, 134, 40), right=(9, 144, 40), under=(0, 126, 29), support=(0, 132, 29)), add, "pump")
slots(swiss_pump, (91, 158), 40.5, 14, GROOVE)
swiss_pump.paint((abs(X) > 7) & (Z > 45), EDGE)
rail(swiss_pump, (92, 156), 29)
for y in range(93, 156, 7):                                           # and round holes above them
    swiss_pump.paint(cross(1.3, (-10, 10), y, 45), GROOVE)


# Rails over the receiver of the ADD. Its stock lies around them when it is folded, and `z` 60 is the top of that receiver.

def bee_rail(name, top, color, dark):
    p = Part(name, "rail", (0, 40, 60), sight=(0, 40, top))
    p.put(box(4, (22, 59), (60, top)), color)
    p.put(box(4, (22, 59), (top - 1, top)) & every(4, 2), 0)
    p.put((abs(X) > 3) & (Z > top - 4) & (Z < top - 3), 0).paint((Z < 61), dark)
    for y in (27, 54):
        p.put((X ** 2 + (Y - y) ** 2 < 3) & (Z > top - 2) & (Z < top - 1), STEEL)
    return p


bee_square_rail = bee_rail("bee_square_rail", 69, SILVER_DARK, PART)
# With a groove, to see the front sight along it when nothing is on it.
bee_square_rail.put(box(2, (21, 60), (63, 70)), 0)
tall_order_rail = bee_rail("tall_order_rail", 77, PART, GROOVE)
for y in (31, 40, 49):
    tall_order_rail.put(cross(3, (-6, 6), y, 67.5), 0)
# Hollow, so that the gun's own sights can be used through it.
tall_order_rail.put(box(3, (21, 60), (63, 74)), 0)
tall_order_rail.paint((abs(X) > 3) & (Z > 71) & (Z < 72), RED)


# Stocks. Those of the ADD go on the rear of its receiver, from `z` 36 to 57.

ADD_STOCK, BERNARD_STOCK = (0, 0, 52), (0, 0, 41)


def solid_stock(name, main, dark, end=-60):
    """Its comb drops a little towards the shoulder, and its underside rises from there."""
    p = Part(name, "stock", ADD_STOCK)
    comb, belly = 56 + (Y * 0.07), np.where(Y > -14, 36, 36 + (Y + 14) * 0.52)
    p.put((abs(X) < 6) & (Y > end) & (Y < 0) & (Z < comb) & (Z > belly), main)
    p.put((abs(X) > 4) & (Y < 0) & ((Z > comb - 2) | (Z < belly + 2)), 0)
    p.put((abs(X) < 6) & (Y > end - 4) & (Y < end) & (Z < 53) & (Z > 11), RUBBER).paint((Y < end) & (((Z - 0.5) % 4) < 1), GROOVE)
    p.put((abs(X) > 5) & (Y < end) & ((Z > 51) | (Z < 13)), 0)
    p.put((abs(X) < 7) & (Y > -5) & (Y < 0) & (Z > 36) & (Z < 57), PART)
    return p.paint((abs(X) < 6) & (Y > end) & (Y < end + 1), dark)


lumberjack_stock = solid_stock("lumberjack_stock", WOOD, WOOD_DARK)
grain = np.sin((Z - 0.5) * 1.3 + np.sin((Y - 0.5) * 0.11 + (X > 0) * 2) * 2.4)
inside = (Y < -5) & (Y > -59)
lumberjack_stock.paint(inside & (grain > 0.75), WOOD_DARK).paint(inside & (grain < -0.85), WOOD_LIGHT)
lumberjack_stock.put(cross(2, (-7, 7), -46, 26) & (abs(X) > 5), STEEL)

add_fixed_stock = solid_stock("add_fixed_stock", ink("#232427"), ink("#1a1b1d"))
add_fixed_stock.paint(inside & (abs(X) > 5) & (Z > 33) & (Z < 47) & (Y < -12) & (Y > -52) & ((Y + Z) % 5 < 1), ink("#1a1b1d"))
add_fixed_stock.paint(inside & (abs(X) > 5) & (Z > 48) & (Z < 49), EDGE)

# Two tubes, a pad and nothing else.
bare_bones_stock = Part("bare_bones_stock", "stock", ADD_STOCK)
bare_bones_stock.put(box(7, (-5, 0), (36, 57)), PART).put(box(4, (-8, -5), (40, 55)), PART)
bare_bones_stock.put(tube(2.8, (-58, -5), 51), SILVER_DARK)
for y in range(-56, -4):
    bare_bones_stock.put((X ** 2 + (Z - (40 + (y + 5) * 0.46)) ** 2 < 7) & (Y > y) & (Y < y + 1), SILVER_DARK)
bare_bones_stock.put(box(3, (-34, -30), (30, 51)), PART).put(box(4, (-50, -14), (52, 56)), RUBBER)
bare_bones_stock.put(box(5, (-62, -57), (12, 55)), RUBBER).paint((Y < -57) & (((Z - 0.5) % 4) < 1), GROOVE)

# A tube to slide along, with the notches that it stops at.
slide_whistle_stock = Part("slide_whistle_stock", "stock", BERNARD_STOCK)
slide_whistle_stock.put(box(6, (-6, 0), (34, 47)), PART).put(tube(4.4, (-44, -5), 42), SILVER_DARK)
for y in range(-40, -8, 7):
    slide_whistle_stock.put((abs(X) < 1.6) & (Y > y) & (Y < y + 3) & (Z < 39), 0)
slide_whistle_stock.put(tube(6.2, (-46, -26), 42), POLY).put(box(5, (-46, -28), (44, 50)), POLY)
slide_whistle_stock.put((abs(X) < 4) & (Y > -46) & (Y < -26) & (Z < 40) & (Z > 12) & (Z > 38 + (Y + 26) * 1.5), POLY)
slide_whistle_stock.put((abs(X) < 5) & (Y > -42) & (Y < -36) & (Z < 34) & (Z > 26), 0)
slide_whistle_stock.put(box(5, (-51, -46), (10, 50)), RUBBER).paint((Y < -46) & (((Z - 0.5) % 4) < 1), GROOVE)
slide_whistle_stock.put(cross(2, (-7, 7), -30, 37), STEEL).paint((abs(X) > 4) & (Z > 47) & (Z < 48) & (Y > -46), EDGE)

# A hoop on two arms that turn at the rear of the receiver, at `y` 4 and `z` 50. Over the top, one looks through it.
hula_hoop_stock = Part("hula_hoop_stock", "stock", BERNARD_STOCK)
STEELY = ink("#3c3f44")
for x in ((-10, -7), (7, 10)):
    hula_hoop_stock.put(cross(4.2, x, 4, 50), PART).paint(cross(1.6, x, 4, 50), STEEL)
hula_hoop_stock.put((abs(X) > 7) & (abs(X) < 10) & (Y > -52) & (Y < 3) & (Z > 42) & (Z < 46), STEELY)
hula_hoop_stock.put((abs(X) > 7) & (abs(X) < 10) & (Y > 0) & (Y < 4) & (Z > 43) & (Z < 50), STEELY)
hoop = (abs(X) < 10) & (Y > -56) & (Y < -50) & (Z > 12) & (Z < 47) & (abs(X) + (30 - Z) < 24)
hula_hoop_stock.put(hoop & ~((abs(X) < 7) & (Z > 17)), RUBBER)
hula_hoop_stock.paint((Y < -50) & (((Z - 0.5) % 4) < 1), GROOVE)

PARTS = [bernard_long_tube, tony_tube, carbon_copy_tube, add_long_tube, bernard_choke_barrel, add_choke_adapter, add_duck_bill,
         choke_artist, loose_cannon, silentco_salvage, tony_slots, swiss_pump, bee_square_rail, tall_order_rail, lumberjack_stock,
         add_fixed_stock, bare_bones_stock, slide_whistle_stock, hula_hoop_stock]

if __name__ == "__main__":
    for part in PARTS:
        print(*part.save(sys.argv[1]))
