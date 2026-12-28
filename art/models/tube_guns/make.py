"""The Bernard and the ADD, taken apart. Run from this folder: make.py ../../../packs/core

They were modelled in one piece, in VoxEd, and approved like that: `../bernard` and `../add`. Here they are cut into what
comes off the real ones and what moves on them. What was hidden is filled in, and put together they look the same."""
import sys

import add
import bernard

for gun in (bernard, add):
    gun.make(sys.argv[1])
