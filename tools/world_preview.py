"""Render a top-down map of the world and check determinism.

    python tools/world_preview.py [seed] [origin_x] [origin_y] [out.png]
"""
import os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from PIL import Image
from forest.world import World, TILE

SIZE = 2000
COL = {"forest": (28, 52, 26), "edge": (62, 92, 38), "grass": (122, 160, 52),
       "meadow": (190, 205, 80)}
TREE = (8, 22, 12)


def main():
    a = sys.argv
    seed = int(a[1]) if len(a) > 1 else 1
    ox = int(a[2]) if len(a) > 2 else -SIZE // 2
    oy = int(a[3]) if len(a) > 3 else -SIZE // 2
    out = a[4] if len(a) > 4 else "world_preview.png"
    w = World(seed)
    t0 = time.time()
    img = Image.new("RGB", (SIZE, SIZE))
    px = img.load()
    for ty in range(oy // TILE, (oy + SIZE) // TILE + 1):
        for tx in range(ox // TILE, (ox + SIZE) // TILE + 1):
            col = COL[w.ground_tile(tx, ty)]
            for y in range(max(0, ty * TILE - oy), min(SIZE, ty * TILE - oy + TILE)):
                for x in range(max(0, tx * TILE - ox), min(SIZE, tx * TILE - ox + TILE)):
                    px[x, y] = col
    trees = w.trees_in((ox, oy, SIZE, SIZE))
    for x, y, v in trees:
        for dy in range(-3, 2):
            for dx in range(-2, 3):
                X, Y = x - ox + dx, y - oy + dy
                if 0 <= X < SIZE and 0 <= Y < SIZE:
                    px[X, Y] = TREE
    img.save(out)
    # determinism: fresh world, same query, and after streaming away and back
    w2 = World(seed)
    ok = w2.trees_in((ox, oy, SIZE, SIZE)) == trees
    w.update(0, 0); w.update(50000, 50000); w.update(0, 0)
    ok = ok and w.trees_in((ox, oy, SIZE, SIZE)) == trees
    print(f"{len(trees)} trees, {time.time()-t0:.1f}s, deterministic={ok}, chunks={len(w.chunks)}")
    # frame cost
    t1 = time.time()
    for i in range(200):
        w.trees_in((i * 7, i * 5, 448, 280))
    print(f"trees_in frame: {(time.time()-t1)/200*1000:.2f} ms (warm)")
    c = w.clearing
    fr = sum(c(x, y) > .5 for x in range(ox, ox+SIZE, 40) for y in range(oy, oy+SIZE, 40)) / (SIZE//40)**2
    print(f"clearing fraction ~{fr:.2f}; wrote {out}")


if __name__ == "__main__":
    main()
