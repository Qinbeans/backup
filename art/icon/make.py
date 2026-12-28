#!/usr/bin/env python3
"""Draws the icon of the game: the first letter of the title, on the screen of the terminal.

32 pixels wide, and each is made 8 large. Needs PIL; the same script always draws the same
picture.

    python3 art/icon/make.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).with_name("backup.png")
WIDE, LARGE = 32, 8

# Those of the menus and of the terminal.
LETTER, SHADOW, CURSOR = (208, 214, 188), (4, 6, 5), (255, 176, 72)
FRAME, EDGE, SCREEN, LINE = (74, 62, 42), (46, 38, 27), (12, 46, 28), (9, 37, 23)

# As raylib draws it, which has the letters of the title.
B = ["#####.", "#....#", "#....#", "#####.", "#....#", "#....#", "#....#", "######"]


def main():
    icon = Image.new("RGBA", (WIDE, WIDE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(icon)
    draw.rounded_rectangle((0, 0, 31, 31), 3, EDGE)
    draw.rounded_rectangle((0, 0, 31, 29), 3, FRAME)
    draw.rectangle((3, 3, 28, 26), SCREEN)
    for y in range(4, 27, 2):
        draw.line((3, y, 28, y), LINE)
    for away, colour in ((1, SHADOW), (0, LETTER)):
        for y, row in enumerate(B):
            for x, dot in enumerate(row):
                if dot == "#":
                    left, top = 6 + 2 * x + away, 7 + 2 * y + away
                    draw.rectangle((left, top, left + 1, top + 1), colour)
    draw.rectangle((21, 21, 25, 22), CURSOR)
    icon.resize((WIDE * LARGE,) * 2, Image.Resampling.NEAREST).save(OUT, optimize=True)


if __name__ == "__main__":
    main()
