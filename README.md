# Pixel Forest

![Pixel Forest: lying in the grass, walking, jumping and settling back down](docs/demo.gif)

Desktop pixel-art puzzle game in Rust ([macroquad](https://macroquad.rs)), without words. High-angle
view of a pine forest: a sunny meadow runs diagonally down to the right through densely packed tiered
pines, sunlight pours in from the top-left, and near-black foreground pines frame the bottom. The boy
only walks left/right (right is downhill, left uphill). The game is a descent: the further down he
goes, the more he has to let go of.

**Chapter 1, the Meadow (wanting).** It opens in the past, in warm late light, with a taller figure
who is never explained. They stroll up the meadow together, the other one leading with the kite under
their arm; on the hilltop they put it up and hand him the string. They fly it for a while, until a
gust tears it out of his hand and into the pine at the edge of the hilltop, high up, its string
hanging down. No jump reaches it. The other one walks over and gets down on their hands and knees
under it: climb onto their back, and from there a jump catches the string, and he pulls the kite down
(it tears on the branches). He sits down in the grass with it and cries; the other one comes over,
kneels beside him and puts an arm round him, and after a while he gets up. The other one lies back in
the grass; lie down beside them. Everything in the past goes slowly, at a stroll. The picture goes dark, and he wakes alone on the same hilltop, a broken end of string in his hand, the
kite far off downhill. (In the wood the kite snags just as high, and there is no one to kneel for
him.) Following it:

- a brook with one stepping stone missing: carry a stone to it and let it go;
- the lone pine the kite gets caught in: no jump reaches it; only lying still brings the wind that
  frees it, and the wind takes it on downhill;
- a deep stream, too wide to jump, and an old rope swing hanging from a tree on the bank out over
  the water. Someone used to push him on swings; this one he has to work himself: jump for the
  rope, lean the way it swings (left and right in time) to go higher, and let go (the jump key) when
  it would carry him over. Let go too soon, or on the way back, and he drops into the water and
  wades back out to try again (`src/swing.rs`).

Lying still anywhere, he remembers: the light warms and the other one is there again, wherever that
place keeps them: beside him in the grass, standing in a brook where a stone is missing, under the
pine looking up. They fade in and out smoothly. The further downhill, the fainter it gets. When he gets up, they
don't go at once: they turn and watch him walk away, and only then fade. Then he walks on for a while
as the meadow closes into the forest around him, and it becomes the wood without a break.

**Chapter 2, the Wood (holding on).** Where the meadow closes, the wood begins: dim under the
trees, with light only coming down in shafts. The kite drifts on ahead and snags in a dead tree.
The pace is slower (he walks more gently, the picture comes up slowly), and nothing is timed
tightly: the puzzles are in what to do, and in what order.

- a creek whose first stepping stone is gone, the next too far out to reach from the bank. A
  boulder lies on the bank, too heavy to carry but not to push: pushed over the edge it sinks
  into the creek, its top level with the bank. Only from the end of it is the gap close enough to
  drop the loose stone into. So the boulder goes in first, then the stone, then he hops across;
- a great fallen trunk along the path, too high to climb even from a boulder. A second boulder
  lies on the path before it: pushed against the trunk, with a stone set on top of it, it makes a
  step high enough. No loose stones are left this side of the creek, only its own stepping
  stones: the last one can be lifted out from the bank (and then there is no way back across);
- the kite, snagged in the dead tree over the trunk, its string hanging down: out of reach from
  anywhere but the top of the trunk, where a jump catches it. He holds it again, and
  while he does the light is warm, the old music comes back softly, and the other one walks
  beside him;
- the dark: a long stretch with no light, which he will not walk into. Holding the kite he can:
  it is the only light there, a glow around him with the trees just visible beyond it. A boulder
  lies across the path in there, and he cannot push it with the kite in his arms: he sets the
  kite down, pushes as far as its light reaches, goes back for it, sets it down further on, and
  pushes again, until the boulder goes into the stream. Then the stream he has to jump, and he cannot with his arms full; setting the kite down
  leaves him in the dark. Where the trees open and the wind gets through, he lies down beside it
  and the wind lifts it on its string: he flies it again, as he did on the hill, with the other
  one watching, and with his hands free he can jump. Where the trees close in, it comes down
  into his arms again;
- a narrow ravine on the far side: an easy jump, but not with his arms full. He can set the kite
  down at the edge (the other one kneels beside it, and stays with it) and pick it up again as
  often as he likes (wherever he sets it down, they kneel by it). Only when he jumps across without
  it is it gone: he turns back, and the other one takes it up into their arms and looks at him, the
  music rises, and they walk slowly to the edge and down into the ravine, fading as they go. He
  walks on alone.

The meadow and the wood are one world: he walks out of the one and into the other. After the wood fades out, any key starts
again from the meadow. `--chapter 2` (or `PF_CHAPTER=2`) starts in the wood.

There are no words, but in the meadow small pictures over his head show what to do next
(`src/hints.rs`; the wood is left to the player, with none). Close
to the place for it, the key shows with a picture of what it does: C and a figure lying down, E with
an arrow up (take it up) or down (set it down, or into the water), the jump key with a hop over. A
small arrow bobs over the thing it is about: the stone to take, the gap it goes in, the stepping
stone to lift. Standing about (or walking into
a bank or a wall) anywhere else for a moment, double arrows point the way to the next thing to do.
`cargo run --release --example hint_bot -- 1` plays the meadow following nothing but the hints.

Everything you hear is made in code at start-up (`src/sound.rs`): wind in the grass and pines that
rises with the gusts, the brook as you come near it, birds in the open meadow, footsteps, splashes and
stones, and a slow piece of music that plays in the past and comes back only while he remembers.

Run: `cargo run --release -- [seed]` (the release binary is `target/release/pixel-forest`). For
Windows, with real fullscreen and sound when the code lives in WSL: `cargo build --release --target
x86_64-pc-windows-gnu`, then run `target/x86_64-pc-windows-gnu/release/pixel-forest.exe`.
Controls: A/D or arrows walk (walking downhill into a boulder, with empty hands, pushes it),
Space/W/Up jump (onto a stone, a boulder, up a trunk), E/S/Down pick up or put down (a stone, the
kite, a stepping stone from the bank; facing a boulder, the stone goes on top of it), C lie down /
get up,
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
- `src/wood.rs` – Chapter 2: its layout, the creek's remembered stones, the trunk, the kite and
  the one who walks beside him while he holds it, the dark, and letting go at the ravine.
- `src/chapter.rs` – the chapters' shared rules (memory, stones, brooks, the kite, hints) and
  Chapter 1: its layout, the kite, stones and stepping stones, the remembered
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
a screenshot of each beat to `shots/run_*.png` (it reports `STUCK` if the chapter can't be finished;
`PF_CHAPTER=2` plays the wood);
`cargo run --release --bin sprite_sheet` writes every sprite to `tools/sprite_sheet.png`;
`cargo run --release --bin world_preview [seed] [origin_x] [out.png]` draws a side-view map of the
world and checks that it regenerates identically.
