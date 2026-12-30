"""The pages of the moor: sheets that people wrote on, without a drawing. What they wrote is in PACK/papers/papers.json."""
import numpy as np

from sheet import Sheet, noise


def ruled(sheet, color, first, every, last, left=0, right=0):
    for y in range(first, last, every):
        sheet.line([(left, y), (sheet.wide - 1 - right, y)], color, much=0.5, worn=0.15)


def moor_school_letter():
    """Printed in blue on thin paper, folded twice for a pocket."""
    sheet = Sheet("moor_school_letter", 172, 156, (222, 218, 200))
    blue = (92, 104, 140)
    for y in (6, 8, 42):
        sheet.line([(12, y), (159, y)], blue, much=0.7)
    sheet.line([(12, 122), (159, 122)], blue, much=0.4, dash=(3, 3))
    sheet.folds((86,), (52, 104))
    sheet.stain(150, 142, 9, (150, 140, 120), 0.3)
    return sheet


def moor_station_page():
    """Out of a thick book with columns, torn at the side where it was bound."""
    sheet = Sheet("moor_station_page", 164, 160, (212, 208, 180))
    line, red = (140, 160, 150), (176, 104, 92)
    ruled(sheet, line, 38, 12, 156)
    for x in (50, 104):
        sheet.line([(x, 22), (x, 98)], red, much=0.6)
    sheet.line([(0, 22), (163, 22)], red, much=0.6)
    sheet.line([(0, 98), (163, 98)], red, much=0.6)
    # The holes of the thread.
    holes = (np.abs(sheet.y % 32 - 16) < 2) & (sheet.x > 2) & (sheet.x < 5)
    sheet.ink(holes, (60, 56, 48), 0.9, 0)
    sheet.folds((), (80,))
    sheet.stain(138, 132, 14, (116, 84, 52), 0.35)
    return sheet


def moor_shop_list():
    """The back of a poster, with tape at the corners, and everybody wrote with what they had."""
    sheet = Sheet("moor_shop_list", 176, 160, (208, 192, 158), 6)
    sheet.line([(10, 49), (165, 49)], (96, 78, 60), much=0.7, wide=2)
    for x, y, lean in ((12, 6, 1), (164, 6, -1), (12, 154, -1), (164, 154, 1)):
        along, across = (sheet.x - x) + lean * (sheet.y - y), (sheet.x - x) - lean * (sheet.y - y)
        sheet.ink((np.abs(along) < 7) & (np.abs(across) < 22), (226, 214, 170), 0.55, 0.1)
    sheet.stain(146, 128, 11, (110, 82, 56), 0.35)
    sheet.folds((), (100,))
    return sheet


def moor_relief_note():
    """The side of a carton, with the waves of it showing through."""
    sheet = Sheet("moor_relief_note", 196, 140, (170, 136, 94), 7)
    sheet.color -= ((sheet.x % 5 == 0) * 5)[..., None]
    worn = noise((sheet.high, sheet.wide), 9, "worn carton") > 0.45
    sheet.ink(worn, (188, 158, 118), 0.4)
    sheet.folds((), (112,), light=10, dark=30)
    for x, y, size in ((176, 22, 6), (150, 84, 9), (184, 104, 4)):
        sheet.stain(x, y, size, (112, 84, 56), 0.4, ring=False)
    return sheet


def moor_letter_to_gran():
    """Letter paper with lines, folded to go into an envelope."""
    sheet = Sheet("moor_letter_to_gran", 160, 132, (230, 224, 208))
    ruled(sheet, (176, 184, 206), 23, 18, 128, 10, 10)
    sheet.folds((), (44, 88))
    sheet.stain(134, 112, 7, (160, 170, 186), 0.35, ring=False)
    return sheet


ALL = (moor_school_letter, moor_station_page, moor_shop_list, moor_relief_note, moor_letter_to_gran)
