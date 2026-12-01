# Pixel Forest

Desktop pixel-art game (Python 3.11 + pygame-ce + numpy). High-angle side view of an endless pine forest;
a boy walks left/right along a winding sunny meadow.

Run: `pip install pygame-ce numpy` then `python main.py [seed]`
Controls: A/D or arrows walk, F11 fullscreen, F12 screenshot (shots/), Esc quit.
`PF_DEMO=1 python main.py 7` auto-walks and saves screenshots to shots/.

Internal resolution 384x216, scaled up with hard pixels (integer nearest-neighbour).
Lighting is palette-strict: it moves each pixel along its colour ramp (forest/palette.RAMPS) with Bayer dithering.
