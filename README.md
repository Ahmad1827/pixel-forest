# Pixel Forest

![Pixel Forest: lying in the grass, walking, jumping and settling back down](docs/demo.gif)

Desktop pixel-art game (Python 3.11 + pygame-ce + numpy). High-angle view of an endless pine forest:
a sunny meadow runs diagonally down to the right through densely packed tiered pines, sunlight pours in
from the top-left, and near-black foreground pines frame the bottom. The boy only walks left/right
(walking right goes downhill along the meadow, left goes uphill).

Run: `pip install pygame-ce numpy` then `python main.py [seed]`
Controls: A/D or arrows walk, Space/W/Up jump, F11 fullscreen, F12 screenshot (shots/), Esc quit.
Stand still and he sits, leans back and lies down in the grass; press a direction and he gets up.
He accelerates and slows down, walks a little faster downhill, kicks up grass at each step,
pushes the grass tufts aside, and casts a soft shadow. Dust motes drift in the sunlit groves.
`PF_DEMO=1 python main.py 7` auto-walks and saves screenshots to shots/.

Internal resolution 320x180, scaled up with hard pixels (integer nearest-neighbour).
Lighting is palette-strict: it moves each pixel along its colour ramp (forest/palette.RAMPS) with Bayer dithering.
