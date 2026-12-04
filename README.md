# Pixel Forest

![Pixel Forest: lying in the grass, walking, jumping and settling back down](docs/demo.gif)

Desktop pixel-art puzzle game in Rust ([macroquad](https://macroquad.rs)), without words. High-angle
view of a pine forest: a sunny meadow runs diagonally down to the right through densely packed tiered
pines, sunlight pours in from the top-left, and near-black foreground pines frame the bottom. The boy
only walks left/right (right is downhill, left uphill). The game is a descent: the further down he
goes, the more he has to let go of.

**Chapter 1, the Meadow (wanting).** It opens in the past, in warm late light: he flies a red kite
with a taller figure who is never explained. They stroll up the meadow together, the other one leading
with the kite under their arm; on the hilltop they hand him the string and let the kite go. After a
while the other one lies back in the grass; lie down beside them. The picture goes dark, and he wakes
alone on the same hilltop, a broken end of string in his hand, the kite far off downhill. Following it:

- a brook with one stepping stone missing: carry a stone to it and let it go;
- the lone pine the kite gets caught in: no jump reaches it; only lying still brings the wind that
  frees it, and the wind takes it on downhill;
- a deep stream where a footbridge used to be. Only the posts are left, and it is too wide to jump.
  Lie down by it and he remembers the bridge whole, with the other one standing on it. When he gets
  up they stay and watch him, and the bridge lasts as long as they do: cross before it fades, or it
  goes from under him;
- a last brook with a stepping stone missing and no stone on that side. The only one lies back by
  the bridge posts. He can't lie down with it in his arms, so he sets it down, remembers the bridge,
  gets up, takes the stone up again and carries it over, slowly, while the bridge lasts.

Lying still anywhere, he remembers: the light warms and the other one is there again, wherever that
place keeps them: beside him in the grass, standing in a brook where a stone is missing, under the
pine looking up, on the bridge. The further downhill, the fainter it gets. When he gets up, they
don't go at once: they turn and watch him walk away, and only then fade. Then the meadow closes into
the dark forest and the picture fades.

There are no words, but small pictures over his head show what can be done when it's new: arrows to
walk (or which way), the C key to lie down, the E key by a stone or at the water, the
jump key at the stepping stones.

Everything you hear is made in code at start-up (`src/sound.rs`): wind in the grass and pines that
rises with the gusts, the brook as you come near it, birds in the open meadow, footsteps, splashes and
stones, and a slow piece of music that plays in the past and comes back only while he remembers.

Run: `cargo run --release -- [seed]` (the release binary is `target/release/pixel-forest`). For
Windows, with real fullscreen and sound when the code lives in WSL: `cargo build --release --target
x86_64-pc-windows-gnu`, then run `target/x86_64-pc-windows-gnu/release/pixel-forest.exe`.
Controls: A/D or arrows walk, Space/W/Up jump, E/S/Down pick up or put down, C lie down / get up,
F11 fullscreen,
F12 screenshot (shots/), M mute, Esc quit. After the chapter fades out, any key starts it again.
Press C and he sits, leans back and lies down in the grass (he never does it by himself); press C
again or a direction and he gets up. Holding a stone, C sets it down beside him first.
He accelerates and slows down, walks a little faster downhill, kicks up grass at each step,
pushes the grass tufts aside, and casts a soft shadow. Carrying a stone he walks slower and can't
jump; to lie down he puts it down first. Falling into the brook just means wading back out.
`PF_DEMO=1 cargo run --release` plays the chapter by itself and saves screenshots to shots/.
`PF_SCALE=n` sets the starting window size (480x270 times n, default 2). `PF_FPS=1` prints frame times.

Internal resolution 480x270 (exactly 4x on 1080p, 8x on 4K), scaled up with hard pixels (integer nearest-neighbour, in physical
pixels so it stays exact on high-DPI screens). When the window is a little smaller than the next
whole step (a maximized window, a 768p TV), it takes that step and trims a sliver off the edges
instead of leaving wide borders. Lighting is palette-strict: it moves each pixel along
its colour ramp (`palette::RAMP`) with Bayer dithering.

## Code

- `src/world.rs` – deterministic world: meadow path, sunlit groves, tree placement in chunks, camera;
  a `Shape` makes it a chapter (where the meadow opens and closes, brooks, hand-placed trees).
- `src/chapter.rs` – Chapter 1: its layout, the kite, stones and stepping stones, the remembered
  bridge, wind, the fades.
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
