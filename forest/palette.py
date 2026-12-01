"""Palette sampled from the reference painting. All art must use only these colours."""
# dark teal shadows -> muted greens -> olive yellows (one ramp, darkest first)
BG0 = (6, 19, 21)       # deepest shadow / foreground silhouettes
BG = (11, 30, 28)       # forest darkness between trees
D1 = (14, 43, 39)       # far tree rows
D2 = (19, 51, 43)
D3 = (31, 65, 47)       # near tree rows
D4 = (39, 75, 50)
M1 = (71, 96, 52)       # half-lit
M2 = (122, 139, 61)     # sunlit body / meadow shade
Y1 = (185, 184, 79)     # sunlit meadow and needles
Y2 = (226, 218, 128)    # brightest sun highlight
# misty shaded grass below the meadow
MIST = (84, 112, 94)
# extras
FLOWER = (238, 234, 206)
SHIRT = (188, 58, 44)
SHIRT_DARK = (118, 34, 34)
PANTS = (44, 54, 96)
PANTS_DARK = (26, 30, 62)
SKIN = (232, 182, 142)
HAIR = (18, 18, 24)
SHOE = (214, 204, 184)

RAMP = [BG0, BG, D1, D2, D3, D4, M1, M2, Y1, Y2]
INK = BG0

# tree tones: 4 shades each, lightest first; index = how much light the tree gets
TONES = [
    (BG, BG0, BG0, BG0),    # 0 backlit silhouette (gets a bright rim)
    (D1, BG, BG, BG0),      # 1 farthest rows
    (D2, D1, D1, BG),       # 2
    (D3, D2, D1, BG),       # 3
    (D4, D3, D2, D1),       # 4 nearest rows
    (M1, D4, D3, D2),       # 5 catching some sun
    (M2, M1, D4, D3),       # 6 sunlit edge
    (Y1, M2, M1, D4),       # 7 full sun (plus small Y2 highlights)
]
FG_TONE = (BG, BG0, BG0, BG0)
