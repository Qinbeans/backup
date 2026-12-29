"""The K47, K74, K74U and K9 with their magazines, and what is made for them. Run from this folder: make.py ../../../packs/core

The scripts of the AR-15s have to be beside this folder."""
import sys
from pathlib import Path

import numpy as np

import attachments
import covers
import muzzles
from guns import GUNS, OTHER_SIZES, UP, pieces
from moves import CLIPS, FOLDS
from shared import MAGAZINE, write_part, write_rig


def main(pack):
    for gun, (title, *made) in GUNS.items():
        away, fold = FOLDS[gun]
        parts = pieces(gun, *made)
        solid, joint, points = parts["stock"]
        parts["stock"] = (solid, tuple(np.array(joint) + (away, 0, 0)), points)
        on = {piece: "body" for piece in parts if piece != "body"} | {"round": "magazine"}
        write_rig(Path(pack) / "weapons" / gun, gun, title, parts, on, CLIPS | {"fold": fold})
    for name, (make, rounds) in OTHER_SIZES.items():
        write_part(Path(pack) / "magazines" / name, name, make(rounds, UP), dict(magazine=np.add(MAGAZINE, (0, 0, UP))))
    for make in muzzles.OWN:
        write_part(Path(pack) / "items" / make.__name__, make.__name__, *muzzles.made(make))
    for make in covers.ALL:
        write_part(Path(pack) / "items" / make.__name__, make.__name__, *make())
    for make in attachments.ALL:
        write_part(Path(pack) / "items" / make.__name__, make.__name__, *attachments.made(make))


if __name__ == "__main__":
    main(sys.argv[1])
