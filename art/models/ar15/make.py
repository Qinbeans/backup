"""The four rifles, their magazine, and every part that goes on them. Run from this folder: make.py ../../../packs/core

Each part is drawn once in its own file, where it is on all four."""
import sys
from pathlib import Path

import barrels
import handguards
import magazine
import muzzles
import sights
import small
import stocks
from clips import CLIPS, selector
from receivers import POINTS, RECEIVERS, SELECTOR
from receivers import selector as lever
from voxels import write_part, write_rig

# Its name, how many positions its selector has, and whether that has a lever on the right too.
RIFLES = {"novacain": ("NovaCain", 2, True), "giselle": ("Giselle", 2, True), "mk4": ("Mk4", 3, False), "mk16": ("Mk16", 3, False)}


def pieces(gun):
    """What it comes with. The sights and what is on the muzzle have models of their own."""
    barrel, end, others = barrels.BARRELS[gun]()
    guard, places = handguards.HANDGUARDS[gun]()
    return {
        "body": (RECEIVERS[gun](), POINTS["grip"], POINTS),
        "barrel": (barrel, barrels.START, barrels.points(end, others)),
        "handguard": (guard, handguards.START, places),
        "selector": (lever(RIFLES[gun][2]), SELECTOR, {}),
        "stock": (stocks.STOCKS[gun](), stocks.START, {}),
        "grip": (small.GRIPS[gun](), small.GRIP, {}),
        "trigger": (small.TRIGGERS[gun](), small.TRIGGER, {}),
        "bolt": (small.BOLTS[gun](), small.BOLT, {}),
        "charging_handle": (small.HANDLES[gun](), small.HANDLE, small.PULL),
        "magazine": (magazine.magazine(), magazine.JOINT, dict(round=magazine.ROUND)),
        "round": (magazine.cartridge(), magazine.ROUND, {}),
    }


def main(pack):
    weapons, items = Path(pack) / "weapons", Path(pack) / "items"
    for gun, (title, positions, _) in RIFLES.items():
        made = pieces(gun)
        on = {piece: "body" for piece in made if piece != "body"} | {"round": "magazine"}
        write_rig(weapons / gun, gun, title, made, on, CLIPS | {"selector": selector(positions)})
    for make in muzzles.MUZZLES:
        name = make.__name__
        write_part(items / name, name, *muzzles.made(make))
    for name in sights.SIGHTS:
        write_rig(items / name, name, name, sights.pieces(name), {})
    solid, end, others = barrels.faxxon_stub()
    write_part(items / "faxxon_stub", "faxxon_stub", solid, dict(barrel=barrels.START) | barrels.points(end, others))
    for name, place, solid, foot in (
            ("mission_thirst_stock", "stock", stocks.mission_thirst(), stocks.START),
            ("feather_bolt", "bolt", small.feather_bolt(), small.BOLT),
            ("rapture_handle", "charging_handle", small.rapture_handle(), small.HANDLE)):
        write_part(items / name, name, solid, {place: foot} | (small.PULL if place == "charging_handle" else {}))


if __name__ == "__main__":
    main(sys.argv[1])
