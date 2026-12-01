# Pixel Forest

Desktop pixel-art game (Python 3.11 + pygame-ce). A boy walks with WASD through an endless pine forest.

Run: `pip install pygame-ce` then `python main.py`

Internal resolution 384x216, scaled up with hard pixels (integer nearest-neighbour).

## Module contract (keep these signatures)
- `forest/palette.py` — the ONLY place colours are defined. Named RGB tuples.
- `forest/sprites.py` (Sharon) — procedural sprites, built once after `pygame.display.set_mode`:
  - `build_trees() -> list[pygame.Surface]` 3-4 pine variants, transparent bg (SRCALPHA), anchor = bottom-centre of trunk.
  - `build_ground() -> dict[str, pygame.Surface]` 16x16 tiles: keys `"forest"` (shaded floor), `"grass"`, `"meadow"` (clearing, with flower specks), `"edge"` (dithered transition). Several variants allowed as `"grass1"`, ... but the base keys must exist.
  - `build_boy() -> dict[str, list[pygame.Surface]]` keys `"down","up","left","right"`, each a list of walk frames; frame 0 = standing. Anchor = bottom-centre (feet).
- `forest/world.py` (Rick):
  - `World(seed:int)`; `world.update(cam_x, cam_y)` streams chunks around the camera and drops far ones.
  - `world.trees_in(rect) -> list[(x, y, variant)]` world-pixel position of trunk base.
  - `world.clearing(x, y) -> float` 0 = deep forest, 1 = open clearing (smooth).
  - `world.ground_tile(tx, ty) -> str` tile key for 16px tile coords.
  - `world.blocked(x, y) -> bool` true at tree trunks (player collision).
  - `Camera` with `x, y` (top-left in world pixels) and `follow(px, py, dt)` smooth.
- `forest/lighting.py` (Dana) — sun rays, canopy shade, vignette.
- `main.py` (Dana) — window, loop, player movement, depth-sorted drawing.
