"""Strict green/yellow forest palette. All art must use only these colours."""
# darkest -> brightest greens
INK        = (14, 28, 22)     # deepest shadow / outlines
DEEP       = (22, 48, 34)     # canopy shade
DARK       = (33, 72, 44)     # dark pine
MID        = (52, 104, 52)    # mid pine
LEAF       = (84, 140, 56)    # lit pine
LIGHT      = (132, 178, 64)   # sunlit grass
SUN        = (190, 212, 86)   # sunlit highlight
GLOW       = (238, 238, 150)  # sun ray / brightest yellow
# extras
TRUNK      = (58, 44, 34)
TRUNK_LIT  = (96, 70, 46)
FLOWER     = (244, 244, 226)
SHIRT      = (196, 52, 44)
SHIRT_DARK = (128, 32, 34)
PANTS      = (36, 38, 52)
SKIN       = (236, 182, 140)
HAIR       = (70, 44, 30)

RAMP = [INK, DEEP, DARK, MID, LEAF, LIGHT, SUN, GLOW]

# Ramps used by lighting: light/shade moves a colour up/down its own ramp.
# Colours not in any ramp (skin, flowers...) only darken via the green ramp's INK at the extremes.
RAMPS = [
    RAMP,
    [INK, TRUNK, TRUNK_LIT],
    [INK, SHIRT_DARK, SHIRT],
    [INK, PANTS],
    [HAIR, SKIN],
    [LIGHT, SUN, FLOWER],
]
