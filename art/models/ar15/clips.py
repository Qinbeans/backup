"""How the pieces move. The rules stretch every clip to their own times."""

NO = [0, 0, 0]
BACK, PULLED = -32, -36                                                             # how far the bolt goes, and the handle


def ease(*keys, steps=8):
    """(seconds, value) keys, slow at both ends of each part."""
    out = [keys[0]]
    for (a, start), (b, end) in zip(keys, keys[1:]):
        for i in range(1, steps + 1):
            t = i / steps
            s = t * t * (3 - 2 * t)
            out.append((a + (b - a) * t, [p + (q - p) * s for p, q in zip(start, end)]))
    return [[round(at, 4), [round(n, 4) for n in value]] for at, value in out]


def track(part, moves=None, keys=None):
    return {"part": part, "keys": keys or [[0, NO]], "moves": moves or [[0, NO]]}


def back(y):
    return [0, y, 0]


def clip(seconds, tracks, *markers):
    return {"duration": seconds, "loop": False, "tracks": tracks, "markers": [{"name": name, "at": at} for name, at in markers]}


trigger = track("trigger", keys=ease((0, NO), (0.02, [-14, 0, 0]), (0.05, [-14, 0, 0]), (0.066, NO)))
# Straight down out of the well, and forwards once it is clear.
magazine = track(
    "magazine", ease((0.08, NO), (0.3, [0, -2, -30]), (0.7, [0, 10, -225]), (1.3, [0, 2, -60]), (1.66, [0, 0, -8]), (1.78, [0, 0, -8]), (1.83, NO)),
    ease((0.08, NO), (0.3, NO), (0.7, [16, 0, 0]), (1.3, [12, 0, 0]), (1.6, NO)))


def selector(positions):
    """At second N it is in its Nth position: ahead, down, and back."""
    return clip(positions - 1, [track("selector", keys=[[n, [-90 * n, 0, 0]] for n in range(positions)])])


OUT, IN, CLOSED = ("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.53)
CLIPS = {
    "fire": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)], [0.036, back(BACK)], [0.066, NO]]), trigger]),
    "fire_last": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)]]), trigger]),
    "check_magazine": clip(1.5, [track("magazine", ease(
        (0.08, NO), (0.45, [0, 0, -34]), (1.05, [0, 0, -34]), (1.32, [0, 0, -4]), (1.45, NO)))]),
    "reload": clip(1.9, [magazine], OUT, IN),
    # The bolt stays back by itself. The handle is pulled to let it go.
    "reload_empty": clip(2.7, [
        magazine, track("charging_handle", ease((2.0, NO), (2.36, back(PULLED)), (2.46, back(PULLED)), (2.53, NO))),
        track("bolt", ease((0, back(BACK)), (2.3, back(BACK)), (2.36, back(BACK - 2)), (2.46, back(BACK - 2)), (2.53, NO))),
    ], OUT, IN, CLOSED),
}
