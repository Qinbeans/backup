"""Makes raylib's own letters, which the game writes with, into a font for the launcher's page.

    python art/launcher/font.py RTEXT_C [OUT]     needs fonttools

RTEXT_C is src/rtext.c of raylib: the build of the game fetches it into
target/debug/build/beam-engine-*/out/build/_deps/raylib-src. It is under the zlib licence, which asks
that changed versions say so: this is one."""

import re
import sys
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

OUT = Path(__file__).parents[2] / "launcher/ui/letters.woff2"
# Units for each pixel, how many pixels a letter is high, and how many are below the line.
UNIT, HIGH, BELOW = 100, 10, 2
WIDE = 128


def numbers(source, name):
    found = re.search(name + r"\[\d+\] = \{(.*?)\}", source, re.S)
    return [int(number, 0) for number in re.findall(r"0x[0-9a-f]+|\d+", found[1])]


def places(widths):
    """Where each letter is in the picture, as raylib finds them."""
    line, x = 0, 1
    for width in widths:
        if x + width + 1 >= WIDE:
            line, x = line + 1, 1
        yield x, 1 + line * (HIGH + 1), width
        x += width + 1


def glyph(is_set, x, y, width):
    pen = TTGlyphPen(None)
    for row in range(HIGH):
        column = 0
        while column < width:
            start = column
            while column < width and is_set(x + column, y + row):
                column += 1
            if column > start:
                left, right = start * UNIT, column * UNIT
                top = (HIGH - BELOW - row) * UNIT
                bottom = top - UNIT
                pen.moveTo((left, bottom))
                for point in ((left, top), (right, top), (right, bottom)):
                    pen.lineTo(point)
                pen.closePath()
            column += 1
    return pen.glyph()


def main():
    source = Path(sys.argv[1]).read_text()
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else OUT
    bits, widths = numbers(source, "defaultFontData"), numbers(source, "charsWidth")

    def is_set(x, y):
        at = y * WIDE + x
        return bits[at // 32] >> (at % 32) & 1

    names, glyphs, advances, letters = [".notdef"], {}, {}, {}
    glyphs[".notdef"], advances[".notdef"] = TTGlyphPen(None).glyph(), (5 * UNIT, 0)
    for code, (x, y, width) in enumerate(places(widths), 32):
        # What is not in Latin-1 has nothing to show.
        if 127 <= code < 160:
            continue
        name = f"uni{code:04X}"
        names.append(name)
        glyphs[name] = glyph(is_set, x, y, width)
        advances[name] = ((width + 1) * UNIT, 0)
        letters[code] = name
    font = FontBuilder(HIGH * UNIT, isTTF=True)
    font.setupGlyphOrder(names)
    font.setupCharacterMap(letters)
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics(advances)
    font.setupHorizontalHeader(ascent=(HIGH - BELOW) * UNIT, descent=-BELOW * UNIT)
    font.setupNameTable({"familyName": "Backup Letters", "styleName": "Regular"})
    font.setupOS2(sTypoAscender=(HIGH - BELOW) * UNIT, sTypoDescender=-BELOW * UNIT,
                  usWinAscent=(HIGH - BELOW) * UNIT, usWinDescent=BELOW * UNIT)
    font.setupPost()
    font.font.flavor = out.suffix[1:] if out.suffix in (".woff", ".woff2") else None
    font.save(out)


main()
