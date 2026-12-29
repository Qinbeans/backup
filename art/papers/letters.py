"""The hands that papers are written in: letters of a few pixels, drawn here one by one. `save` writes one hand as NAME.fnt
and NAME.png, which the engine reads as a font."""
from PIL import Image

# Seven rows of a letter from the top, and two more below the line for those that go there.
SMALL = {
    "a": "|| ##|  #| ###|#  #| ###", "b": "#|#|###|#  #|#  #|#  #|###", "c": "|| ##|#|#|#| ##", "d": "   #|   #| ###|#  #|#  #|#  #| ###",
    "e": "|| ##|#  #|####|#| ###", "f": "  #| #|###| #| #| #| #", "g": "|| ###|#  #|#  #|#  #| ###|   #| ##", "h": "#|#|###|#  #|#  #|#  #|#  #",
    "i": "#||#|#|#|#|#", "j": "  #||  #|  #|  #|  #|  #|# #| #", "k": "#|#|#  #|# #|##|# #|#  #", "l": "#|#|#|#|#|#|##",
    "m": "||## #|# # #|# # #|# # #|# # #", "n": "||###|#  #|#  #|#  #|#  #", "o": "|| ##|#  #|#  #|#  #| ##", "p": "||###|#  #|#  #|#  #|###|#|#",
    "q": "|| ###|#  #|#  #|#  #| ###|   #|   #", "r": "||# #|##|#|#|#", "s": "|| ###|#| ##|   #|###", "t": " #| #|###| #| #| #|  #",
    "u": "||#  #|#  #|#  #|#  #| ###", "v": "||#   #|#   #| # #| # #|  #", "w": "||#   #|# # #|# # #|# # #| # #", "x": "||#  #|#  #| ##|#  #|#  #",
    "y": "||#  #|#  #|#  #|#  #| ###|   #| ##", "z": "||####|   #| ##|#|####",
}
LARGE = {
    "A": " ##|#  #|#  #|####|#  #|#  #|#  #", "B": "###|#  #|#  #|###|#  #|#  #|###", "C": " ##|#  #|#|#|#|#  #| ##", "D": "###|#  #|#  #|#  #|#  #|#  #|###",
    "E": "####|#|#|###|#|#|####", "F": "####|#|#|###|#|#|#", "G": " ###|#|#|# ##|#  #|#  #| ###", "H": "#  #|#  #|#  #|####|#  #|#  #|#  #",
    "I": "###| #| #| #| #| #|###", "J": "  ##|   #|   #|   #|   #|#  #| ##", "K": "#  #|#  #|# #|##|# #|#  #|#  #", "L": "#|#|#|#|#|#|####",
    "M": "#   #|## ##|# # #|# # #|#   #|#   #|#   #", "N": "#   #|##  #|##  #|# # #|#  ##|#  ##|#   #", "O": " ##|#  #|#  #|#  #|#  #|#  #| ##", "P": "###|#  #|#  #|###|#|#|#",
    "Q": " ##|#  #|#  #|#  #|#  #|# ##| ###", "R": "###|#  #|#  #|###|# #|#  #|#  #", "S": " ###|#|#| ##|   #|   #|###", "T": "#####|  #|  #|  #|  #|  #|  #",
    "U": "#  #|#  #|#  #|#  #|#  #|#  #| ##", "V": "#   #|#   #|#   #|#   #| # #| # #|  #", "W": "#   #|#   #|#   #|# # #|# # #|## ##|#   #", "X": "#   #|#   #| # #|  #| # #|#   #|#   #",
    "Y": "#   #|#   #| # #|  #|  #|  #|  #", "Z": "####|   #|  #|  #| #|#|####",
}
OTHERS = {
    "0": " ##|#  #|#  #|#  #|#  #|#  #| ##", "1": " #|##| #| #| #| #|###", "2": " ##|#  #|   #|  #| #|#|####", "3": "###|   #|   #| ##|   #|   #|###",
    "4": "#  #|#  #|#  #|####|   #|   #|   #", "5": "####|#|#|###|   #|   #|###", "6": " ##|#|#|###|#  #|#  #| ##", "7": "####|   #|  #|  #| #| #| #",
    "8": " ##|#  #|#  #| ##|#  #|#  #| ##", "9": " ##|#  #|#  #| ###|   #|   #| ##", ".": "||||||#", ",": "|||||| #|#", ":": "||#||||#", "!": "#|#|#|#|#||#",
    "?": " ##|#  #|   #|  #| #|| #", "-": "||||###", "'": "#|#", '"': "# #|# #", "(": " #|#|#|#|#|#| #", ")": "#| #| #| #| #| #|#", "/": "   #|   #|  #|  #| #| #|#",
    "+": "|||#|###|#".replace("#|###|#", " #|###| #"), "=": "|||###||###", "&": " #|# #|# #| #|# # #|#  #| ## #", ";": "||#|||| #|#", "%": "#   #|   #|  #|  #| #| #|#   #",
}
ROWS = 9
# How a hand differs from these: whether it leans, how far letters leave the line in turn, and whether it has only capitals.
HANDS = {
    "print": {"capitals": True},
    "pencil": {"leans": 1, "bounces": (0, 0, 1, 0, 0, -1)},
    "ink": {"bounces": (0, 1, 0, 0, 1)},
    "chalk": {"leans": 1, "capitals": True},
    "grease": {"capitals": True, "bounces": (0, -1, 0, 1, 0), "bold": True},
    "pen": {"leans": 1, "tall": True},
}


def letter(name, hand, number):
    """The pixels of a letter as (x, y), with one row of room above."""
    rows = {**SMALL, **LARGE, **OTHERS}[name.upper() if hand.get("capitals") else name].split("|")
    at = {(x, y + 1) for y, row in enumerate(rows) for x, dot in enumerate(row) if dot == "#"}
    if hand.get("tall"):
        # One more row for what is higher than the small ones.
        at = {(x, y) if y >= 3 else (x, y - 1) for x, y in at} | {(x, 2) for x, y in at if y == 2 and (x, 3) in at}
    if hand.get("leans"):
        at = {(x + (y < 3) - (y > 7), y) for x, y in at}
        at = {(x - min(x for x, _ in at), y) for x, y in at}
    if hand.get("bold"):
        at |= {(x + 1, y) for x, y in at}
    bounces = hand.get("bounces", (0,))
    by = bounces[number % len(bounces)] if name.isalpha() else 0
    return {(x, y + by) for x, y in at}


def save(name, folder):
    hand, high = HANDS[name], ROWS + 2
    names = [chr(n) for n in range(33, 127) if chr(n).upper() in {**LARGE, **OTHERS}]
    x, chars = 1, [f"char id=32 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=3 page=0 chnl=15"]
    wide = 512
    picture = Image.new("RGBA", (wide, high + 1), (255, 255, 255, 0))
    for number, one in enumerate(names):
        at = letter(one, hand, number)
        across = max(x for x, _ in at) + 1
        for px, py in at:
            picture.putpixel((x + px, py), (255, 255, 255, 255))
        chars.append(f"char id={ord(one)} x={x} y=0 width={across} height={high} xoffset=0 yoffset=0 xadvance={across + 1} page=0 chnl=15")
        x += across + 1
    assert x < wide, x
    picture.save(folder / f"{name}.png")
    (folder / f"{name}.fnt").write_text("\n".join([
        f'info face="{name}" size={high} bold=0 italic=0 charset="" unicode=1 stretchH=100 smooth=0 aa=1 padding=0,0,0,0 spacing=1,1 outline=0',
        f"common lineHeight={high} base=8 scaleW={wide} scaleH={high + 1} pages=1 packed=0 alphaChnl=0 redChnl=4 greenChnl=4 blueChnl=4",
        f'page id=0 file="{name}.png"', f"chars count={len(chars)}", *chars]) + "\n")
