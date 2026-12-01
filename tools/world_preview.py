"""Render a side-view map of the world and check determinism.

    python tools/world_preview.py [seed] [origin_x] [out.png]
Image is 2000 px wide (world x) by 640 tall (world y -320..320).
"""
import os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from PIL import Image, ImageDraw
from forest.world import World

W, H, Y0 = 2000, 640, -320
FOREST, BAND, EDGE = (20, 44, 40), (170, 190, 70), (70, 110, 50)


def main():
    a = sys.argv
    seed = int(a[1]) if len(a) > 1 else 1
    ox = int(a[2]) if len(a) > 2 else -W // 2
    out = a[3] if len(a) > 3 else "world_preview.png"
    w = World(seed)
    t0 = time.time()
    img = Image.new("RGB", (W, H), FOREST)
    d = ImageDraw.Draw(img)
    for sx in range(W):
        x = ox + sx
        py, hw = w.path_y(x), w.half_width(x)
        top, bot = int(py - hw - Y0), int(py + hw - Y0)
        d.line([(sx, top - 6), (sx, top)], fill=EDGE)
        d.line([(sx, bot), (sx, bot + 6)], fill=EDGE)
        d.line([(sx, top), (sx, bot)], fill=BAND)
    trees = w.trees_in((ox, Y0, W, H))
    for x, y, v in trees:                       # back to front
        sx, sy = x - ox, y - Y0
        g = 40 + 25 * v
        d.polygon([(sx, sy - 22), (sx - 6, sy - 2), (sx + 6, sy - 2)], fill=(10, g, 30))
    for x, v in w.foreground_in(ox, ox + W):
        sx = x - ox
        d.polygon([(sx, H - 110), (sx - 25, H), (sx + 25, H)], fill=(4, 12, 16))
    img.save(out)
    ok = World(seed).trees_in((ox, Y0, W, H)) == trees
    w.update(0); w.update(500000); w.update(0)
    ok = ok and w.trees_in((ox, Y0, W, H)) == trees
    print(f"{len(trees)} trees, {time.time()-t0:.1f}s, deterministic={ok}, chunks={len(w.chunks)}")
    t1 = time.time()
    for i in range(200):
        w.trees_in((ox + i * 7, -150 + i % 20, 448, 280))
    print(f"trees_in frame: {(time.time()-t1)/200*1000:.2f} ms (warm)")
    print(f"path_y range {min(w.path_y(ox+i) for i in range(W)):.0f}..{max(w.path_y(ox+i) for i in range(W)):.0f}; "
          f"half_width {min(w.half_width(ox+i) for i in range(W)):.0f}..{max(w.half_width(ox+i) for i in range(W)):.0f}; wrote {out}")


if __name__ == "__main__":
    main()
