# Pixel Forest

![Pixel Forest: lying in the grass, walking, jumping and settling back down](docs/demo.gif)

Desktop pixel-art game in Rust ([macroquad](https://macroquad.rs)). High-angle view of an endless pine forest:
a sunny meadow runs diagonally down to the right through densely packed tiered pines, sunlight pours in
from the top-left, and near-black foreground pines frame the bottom. The boy only walks left/right
(walking right goes downhill along the meadow, left goes uphill).

Run: `cargo run --release -- [seed]` (the release binary is `target/release/pixel-forest`).
Controls: A/D or arrows walk, Space/W/Up jump, F11 fullscreen, F12 screenshot (shots/), Esc quit.
Stand still and he sits, leans back and lies down in the grass; press a direction and he gets up.
He accelerates and slows down, walks a little faster downhill, kicks up grass at each step,
pushes the grass tufts aside, and casts a soft shadow. Dust motes drift in the sunlit groves.
`PF_DEMO=1 cargo run --release -- 7` auto-walks and saves screenshots to shots/.
`PF_SCALE=n` sets the starting window size (320x180 times n, default 3).

Internal resolution 320x180, scaled up with hard pixels (integer nearest-neighbour, in physical
pixels so it stays exact on high-DPI screens). Lighting is palette-strict: it moves each pixel along
its colour ramp (`palette::RAMP`) with Bayer dithering.

## Code

- `src/world.rs` – deterministic endless world: meadow path, sunlit groves, tree placement in chunks, camera.
- `src/lighting.rs` – ground tiles baked once per 64x64 world tile, and the per-frame sun shaft.
- `src/sprites.rs` – procedural pines, the walker's poses, grass tufts, shadows.
- `src/player.rs` – movement, jump and the sit/lie-down state machine.
- `src/fx.rs` – grass flecks, dust motes, swaying tufts.
- `src/render.rs` – the game state and frame composition. The world is painted on the CPU into
  game-pixel layers; everything else is placed at exact screen positions. `compose` returns the
  list of draws, which the window runs on the GPU and `Game::paint` runs on the CPU (screenshots).
- `src/main.rs` – window, input and the main loop.

Tools: `cargo run --release --bin sprite_sheet` writes every sprite to `tools/sprite_sheet.png`;
`cargo run --release --bin world_preview [seed] [origin_x] [out.png]` draws a side-view map of the
world and checks that it regenerates identically.
