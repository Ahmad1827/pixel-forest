# Pixel Forest

![Pixel Forest: lying in the grass, walking, jumping and settling back down](docs/demo.gif)

Desktop pixel-art puzzle game in Rust ([macroquad](https://macroquad.rs)), without words. High-angle
view of a pine forest: a sunny meadow runs diagonally down to the right through densely packed tiered
pines, sunlight pours in from the top-left, and near-black foreground pines frame the bottom. The boy
only walks left/right (right is downhill, left uphill). The game is a descent: the further down he
goes, the more he has to let go of.

**Chapter 1, the Meadow (wanting).** It opens in the past, in warm late light: he flies a red kite
on the hilltop with a taller figure who is never explained, and stand still and they lie down in the
grass together. The picture goes dark, and he wakes alone on the same hilltop, a broken end of string
in his hand, the kite far off downhill. Following it: a brook with one stepping stone missing (carry a
stone there and let it go), the lone pine the kite gets caught in (no jump reaches it; only lying still
brings the wind that frees it, and the wind takes it on into the wood), and a cairn where a stone can
be added and nothing happens.

Lying still anywhere, he remembers: the light warms and the other one is there again, wherever that
place keeps them: beside him in the grass, standing in the brook where the stone is missing, under the
pine looking up, kneeling at the cairn. The further downhill, the fainter it gets. When he gets up,
they don't go at once: they turn and watch him walk away, and only then fade.

At the edge of the wood he stops once and looks back up the hill. Lie down there and it all comes back
one last time, as clearly as on the hilltop: the other one sits up, looks at him a while, lies back down
and is gone while he is still lying there. After that, lying still brings nothing back. Then the meadow
closes into the dark forest and the picture fades.

Run: `cargo run --release -- [seed]` (the release binary is `target/release/pixel-forest`).
Controls: A/D or arrows walk, Space/W/Up jump, E/S/Down pick up or put down, F11 fullscreen,
F12 screenshot (shots/), Esc quit. After the chapter fades out, any key starts it again.
Stand still and he sits, leans back and lies down in the grass; press a direction and he gets up.
He accelerates and slows down, walks a little faster downhill, kicks up grass at each step,
pushes the grass tufts aside, and casts a soft shadow. Carrying a stone he walks slower and can't
jump; to lie down he puts it down first. Falling into the brook just means wading back out.
`PF_DEMO=1 cargo run --release` plays the chapter by itself and saves screenshots to shots/.
`PF_SCALE=n` sets the starting window size (320x180 times n, default 3).

Internal resolution 320x180, scaled up with hard pixels (integer nearest-neighbour, in physical
pixels so it stays exact on high-DPI screens). Lighting is palette-strict: it moves each pixel along
its colour ramp (`palette::RAMP`) with Bayer dithering.

## Code

- `src/world.rs` – deterministic world: meadow path, sunlit groves, tree placement in chunks, camera;
  a `Shape` makes it a chapter (where the meadow opens and closes, brooks, hand-placed trees).
- `src/chapter.rs` – Chapter 1: its layout, the kite, stones and stepping stones, wind, the fades.
- `src/demo.rs` – an autopilot that plays the chapter (PF_DEMO and `chapter_run`).
- `src/lighting.rs` – ground tiles baked once per 64x64 world tile, and the per-frame sun shaft.
- `src/sprites.rs` – procedural pines, the walker's poses, grass tufts, shadows.
- `src/player.rs` – movement, jump and the sit/lie-down state machine.
- `src/fx.rs` – grass flecks and splashes, dust motes, swaying tufts, wind-blown seeds.
- `src/render.rs` – the game state and frame composition. The world is painted on the CPU into
  game-pixel layers; everything else is placed at exact screen positions. `compose` returns the
  list of draws, which the window runs on the GPU and `Game::paint` runs on the CPU (screenshots).
- `src/main.rs` – window, input and the main loop.

Tools: `cargo run --release --bin chapter_run` plays the chapter headless with the autopilot and saves
a screenshot of each beat to `shots/run_*.png` (it reports `STUCK` if the chapter can't be finished);
`cargo run --release --bin sprite_sheet` writes every sprite to `tools/sprite_sheet.png`;
`cargo run --release --bin world_preview [seed] [origin_x] [out.png]` draws a side-view map of the
world and checks that it regenerates identically.
