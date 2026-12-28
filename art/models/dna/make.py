"""The HYNA and the Canis, and every part that is made for them. Run from this folder: make.py ../../../packs/core

They have the same upper half, so most parts go on both. The scripts of the AR-15s have to be beside this folder."""
import sys
from pathlib import Path

import barrels
import bodies
import irons
import muzzles
import small
import stocks
from moves import CLIPS
from shared import BORE, write_part, write_rig

import magazine                                                                      # of the AR-15s

TITLES = {"hyna": "HYNA", "canis": "Canis"}


def pieces(gun):
    """What is cut from the gun's own model."""
    points = {"hyna": bodies.HYNA, "canis": bodies.CANIS}[gun]
    barrel, end = barrels.OWN[gun]()
    own = {
        "body": (getattr(bodies, gun)(), points["grip"], points),
        "barrel": (barrel, barrels.START, dict(muzzle=(0, end, BORE))),
        "bolt": (small.BOLTS[gun](), small.BOLT, {}),
        "charging_handle": (small.HANDLES[gun](), small.HANDLE, {}),
        "trigger": (getattr(small, f"{gun}_trigger")(), small.TRIGGERS[gun], {}),
        "selector": (small.selector(gun), small.SELECTORS[gun], {}),
        "magazine": (magazine.magazine(), magazine.JOINT, dict(round=magazine.ROUND)),
        "round": (magazine.cartridge(), magazine.ROUND, {}),
    }
    return own | ({"stock": (stocks.hyna_stock(), stocks.START, {})} if gun == "hyna" else {"cheek": (small.canis_cheek(), small.CHEEK, {})})


def main(pack):
    weapons, items = Path(pack) / "weapons", Path(pack) / "items"
    for gun, title in TITLES.items():
        made = pieces(gun)
        on = {piece: "body" for piece in made if piece != "body"} | {"round": "magazine"}
        write_rig(weapons / gun, gun, title, made, on, CLIPS[gun])
    for make in muzzles.MUZZLES:
        write_part(items / make.__name__, make.__name__, *muzzles.made(make))
    for make in barrels.OTHERS:
        solid, end = make()
        write_part(items / make.__name__, make.__name__, solid, dict(barrel=barrels.START, muzzle=(0, end, BORE)))
    write_rig(items / "dna_irons", "dna_irons", "DNA irons", irons.dna_irons(), {"front": "rear"})
    for place, foot, make in (
            ("stock", stocks.START, stocks.midwife_stock), ("bolt", small.BOLT, small.second_cut_bolt),
            ("charging_handle", small.HANDLE, small.klaw_handle), ("charging_handle", small.HANDLE, small.folding_handle),
            ("trigger", small.TRIGGERS["canis"], small.tight_link), ("cheek", small.CHEEK, small.mutton_chop),
            ("grip", small.GRIP, small.kung_foo_grip)):
        write_part(items / make.__name__, make.__name__, make(), {place: foot})


if __name__ == "__main__":
    main(sys.argv[1])
