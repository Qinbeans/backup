"""Bags on the back of whoever wears them, each as large as its own model in art/models/armour is.

They keep their shape and their place on the back in every pose: a helmet may touch one."""
import numpy as np

# The shoulders are at 50 and the belt ends at 31. Every bag begins at the shoulders and ends over the belt, and what
# is too tall for that goes up behind the head.
SHOULDERS = 50
# How far the larger ones lean back, in degrees, on whoever lies on their belly: the head needs some of that room.
# Their straps are pieces of their own, NAME_straps, and stay on the shoulders.
LEANS = {"hiking_pack": 6, "rucksack": 8, "expedition_pack": 10}
# How far each is pressed flat below whoever fell on it.
FLAT = {
    "sling_bag": (0, 3, 0), "day_pack": (0, 4, 0), "backpack": (0, 3, 0), "hiking_pack": (0, 5, -1),
    "rucksack": (0, 6, -2), "expedition_pack": (0, 8, -3),
}


def bags(b, of, backpack, torso):
    """All of them as parts of the player's body, on `torso`. `backpack` is that of the bandit."""
    pick, Part = b.pick, b.Part
    dark, buckle = of("1a1c1c"), of("948862")

    def is_body(x, y, z):
        at = np.array((x, y, z)) - torso.low
        return bool((at >= 0).all() and (at < torso.cells.shape).all() and torso.cells[tuple(at)])

    def straps(x, y, z, apart=(4.4, 6.4)):
        """Over both shoulders and down the chest. What else is worn there hides them."""
        if not apart[0] < abs(x + 0.5) < apart[1] or not 37 <= z < 51 or y < -4:
            return 0
        if is_body(x, y, z) or not (is_body(x, y - 1, z) and y > 0 or is_body(x, y, z - 1) and z > 44):
            return 0
        return buckle if z == 40 else dark

    def boxed(x, y, z, wide, low, high, near, far, p=5):
        """Whether it is in something with round corners, whose back is at `far`."""
        middle, tall = (low + high) / 2, (high - low) / 2
        return far <= y < near and (abs(x + 0.5) / wide) ** p + (abs(z + 0.5 - middle) / tall) ** p <= 1

    def roll(x, y, z, cy, cz, r, half, cloth):
        side = abs(x + 0.5)
        if side < half and np.hypot(y + 0.5 - cy, z + 0.5 - cz) < r:
            return dark if half * 0.45 < side < half * 0.45 + 1.4 else pick(cloth)
        return 0

    def sling_bag(x, y, z):
        """Across the back, on one strap that goes over the right shoulder."""
        cloth, seam = [of("4a5058"), of("434950"), of("525962")], of("2c3036")
        z -= 5
        across = (x + 0.5) * 0.94 + (z - 38) * 0.34                    # it hangs a little askew
        along = (z - 38) * 0.94 - (x + 0.5) * 0.34
        if -8 <= y < -4 and (across / 5.2) ** 4 + (along / 7.0) ** 4 <= 1:
            return seam if y == -8 and (abs(along - 2) < 0.6 or abs(across) > 4.2) else pick(cloth)
        if y == -9 and abs(across) < 3.6 and -5.5 < along < 0:
            return seam if along > -1.2 else pick(cloth)
        z += 5
        on = abs((x + 0.5) - (z - 40) * 0.62) < 1.3                    # up to the right shoulder, and down to the left hip
        if on and 33 <= z < 51 and not is_body(x, y, z) and (is_body(x, y - 1, z) and y > 0 or is_body(x, y + 1, z) and y < 0 or is_body(x, y, z - 1) and z > 44):
            return dark
        return 0

    def day_pack(x, y, z):
        cloth, seam = [of("783e28"), of("6c3824"), of("84462e")], of("4a2416")
        side, z = abs(x + 0.5), z - 4
        if boxed(x, y, z, 6.2, 31, 46, -4, -9, 4):
            return seam if y == -9 and abs(z - 41) < 1 else pick(cloth)
        if -11 <= y < -9 and 32 <= z < 39 and side < 4.6:
            return seam if z in (38, 36) or side > 3.8 else pick(cloth)
        if z == 46 and y == -6 and side < 2:
            return dark
        return straps(x, y, z + 4)

    def hiking_pack(x, y, z):
        """Narrow and high, with a mat on top."""
        cloth, seam, mat = [of("345c60"), of("2e5256"), of("3c686c")], of("1e3638"), [of("8c8054"), of("80744c")]
        side, z = abs(x + 0.5), z - 3
        if z >= 47:
            return roll(x, y, z, -8.4, 49.4, 2.5, 7.2, mat)
        if boxed(x, y, z, 6.6, 29, 47, (-5 if z > 43 else -4), -11):
            return dark if y == -11 and 3 < side < 4.2 else seam if z == 41 else pick(cloth)
        if -13 <= y < -11 and 30 <= z < 38 and side < 4.8:
            return seam if z in (35, 37) else pick(cloth)
        if 6 <= side < 8.4 and -10 <= y < -6 and 30 <= z < 38:
            return seam if z == 37 else pick(cloth)
        return straps(x, y, z + 3)

    def rucksack(x, y, z):
        """As wide as the back, with a lid, side pockets and a roll."""
        cloth, seam, mat = [of("545c3c"), of("4b5236"), of("5e6644")], of("343a24"), [of("424634"), of("3a3e2e")]
        side, z = abs(x + 0.5), z - 4
        if z >= 49:
            return roll(x, y, z, -9.4, 50.6, 2.5, 8.8, mat)
        if boxed(x, y, z, 8.2, 28, 49.6, (-6 if z > 43 else -4), -12):
            return seam if z == 44 or z > 44 and side > 6.6 else dark if y == -12 and 3.6 < side < 4.8 else pick(cloth)
        if -14 <= y < -12 and 29 <= z < 38 and side < 5.4:
            return seam if z in (35, 37) or side > 4.6 else pick(cloth)
        if 7 <= side < 10 and -11 <= y < -6 and 29 <= z < 39:
            return seam if z == 38 else pick(cloth)
        return straps(x, y, z + 4)

    def expedition_pack(x, y, z):
        """The largest: wider than the shoulders with its side pockets, and with the roll as high as the ears. The top
        slopes away from the head, which needs that room to look up."""
        cloth, lids, mat = [of("9a7a36"), of("8c6e30"), of("a68642")], [of("4e4a3a"), of("46422f")], [of("565c4e"), of("4c5246")]
        seam, side, z = of("5e4a20"), abs(x + 0.5), z - 3
        if z >= 54:
            return roll(x, y, z, -13, 56.6, 2.7, 10.6, mat)
        if -16 <= y < (-5 if z > 43 else -4) and 28 <= z < 54 - max(0, y + 11) * 0.9 and (side / 8.8) ** 5 + (abs(y + 10.5) / 6.4) ** 6 <= 1:
            if z >= 46:
                return seam if z == 46 or side > 7.6 else pick(lids)
            return dark if y == -16 and 4.4 < side < 6 or z in (33, 41) and side > 6 else b.worn(x, y, z, cloth, [seam], 0.05)
        if -19 <= y < -16 and 29 <= z < 43 and side < 6.6:            # two pockets, one over the other
            return seam if z in (35, 36, 42) or side > 5.6 or side < 0.6 and z > 36 else pick(cloth)
        if 8 <= side < 12 and -15 <= y < -6 and 29 <= z < 45:         # one on each side
            return dark if z == 40 else seam if z == 44 or side > 11 and y in (-15, -7) else pick(cloth)
        return straps(x, y, z + 3)

    # That of the bandit hangs lower.
    behind = slice(0, -4 - backpack.low[1])
    lies = np.argwhere(backpack.cells[:, behind])[:, 2]
    up = SHOULDERS - (lies.max() + 1 + backpack.low[2])
    own = backpack.cells[:, behind].copy()
    backpack.cells[:, behind] = 0
    backpack.cells[:, behind, up:] = own[:, :, :own.shape[2] - up]
    backpack.cells[:, behind, :32 - backpack.low[2]] = 0
    made = [backpack]
    for bag in (sling_bag, day_pack, hiking_pack, rucksack, expedition_pack):
        made.append(Part(bag.__name__, (-12, -19, 28), (12, 9, 63), (0, -4, 30), "torso").fill(bag))
    return [piece for bag in made for piece in parted(bag, Part)]


def parted(bag, Part):
    """A bag, and its straps by themselves if it leans."""
    if bag.name not in LEANS:
        return [bag]
    straps = Part(f"{bag.name}_straps", bag.low, bag.high, (0, -4, 30), "torso")
    chest = slice(-4 - bag.low[1], None)
    straps.cells[:, chest] = bag.cells[:, chest]
    bag.cells[:, chest] = 0
    return [bag, straps]


def leaning(clip):
    return {**clip, "tracks": clip["tracks"] + [{"part": bag, "keys": [[0, (by, 0, 0)]]} for bag, by in LEANS.items()]}


def fallen_on(clip):
    ends = clip["duration"]
    keys = [[0, (0, 0, 0)]]
    return {**clip, "tracks": clip["tracks"] + [
        {"part": bag, "keys": keys, "moves": [[0, (0, 0, 0)], [ends / 3, (0, 0, 0)], [ends, by]]} for bag, by in FLAT.items()]}
