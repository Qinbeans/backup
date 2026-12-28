"""Makes the picture behind the launcher from one of the game's title page.

    python art/launcher/make.py SHOT [OUT]     needs Pillow

SHOT is a picture of `backup --screen title` that has no words on it, 1280 wide. The game draws at a third of
that, so this one is as small as that, too: the page makes it larger again, with hard edges."""

import sys
from pathlib import Path

from PIL import Image

OUT = Path(__file__).parents[2] / "launcher/ui/behind.png"

shot = Image.open(sys.argv[1]).convert("RGB")
small = shot.resize((round(shot.width / 3), round(shot.height / 3)), Image.NEAREST)
# With fewer colours it is much smaller, and looks no different.
small = small.quantize(128, dither=Image.Dither.NONE)
small.save(Path(sys.argv[2]) if len(sys.argv) > 2 else OUT, optimize=True)
