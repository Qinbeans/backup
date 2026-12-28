"""Parts that are made for one gun, and those that others need first. Run from this folder: make.py ../../../packs/core
What fits what, and where that is from, is in docs/research/2026-12-28-what-fits-what.md."""
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent

if __name__ == "__main__":
    pack = sys.argv[1]
    # Both ways to draw have the same names for different things, so each gets a Python of its own.
    if len(sys.argv) == 2:
        for which in ("guns", "rifles"):
            subprocess.run([sys.executable, "-B", str(HERE / "make.py"), pack, which], check=True)
    elif sys.argv[2] == "guns":
        sys.path.insert(0, str(HERE))
        import guns
        for part in [*guns.PARTS, guns.zebra_slide(pack)]:
            print(*part.save(pack))
    else:
        sys.path.insert(0, str(HERE))
        import rifles
        items = Path(pack) / "items"
        rifles.write_part(items / "luther_stock", "luther_stock", rifles.luther_stock(), dict(stock=rifles.stocks.START))
        for make in (rifles.silentco_hider_300, rifles.jaymack_brake_300):
            rifles.write_part(items / make.__name__, make.__name__, *rifles.made(make))
