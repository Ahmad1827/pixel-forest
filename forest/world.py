"""Endless side-view forest: a winding meadow path across an x-infinite world.

Pure Python, no numpy. Everything is deterministic per (seed, x, y), so a
chunk that is dropped and regenerated later is identical.
"""
import math
from bisect import bisect_left

VIEW_W, VIEW_H = 384, 216
CHUNK = 128          # world pixels of x per chunk (chunks span all y)
CELL_W, CELL_H = 14, 10   # tree jitter-grid cell (rows of trees)
TILE = 16
KEEP_RADIUS = 3      # chunks further than this (in x) from the camera are dropped
NUM_VARIANTS = 4
NUM_FG_VARIANTS = 3
TREE_SPAN = 220      # trees exist within path_y +- TREE_SPAN
PATH_AMP = 50.0
FRINGE = 20.0        # clearing() falloff distance outside the band
FG_CELL = 100        # foreground silhouette grid (spacing ~50-200)
CAM_Y_FRAC = 0.5
FRONT_GAP = 38.0     # extra clear ground below the band before front trees start

_M = 0xFFFFFFFFFFFFFFFF


def _hash(seed, a, b, salt=0):
    """64-bit integer mix of (seed, a, b, salt)."""
    h = (seed * 0x9E3779B97F4A7C15 + a * 0xBF58476D1CE4E5B9
         + b * 0x94D049BB133111EB + salt * 0xD6E8FEB86659FD93 + 0x1234567) & _M
    h ^= h >> 30
    h = (h * 0xBF58476D1CE4E5B9) & _M
    h ^= h >> 27
    h = (h * 0x94D049BB133111EB) & _M
    h ^= h >> 31
    return h


def _rand01(seed, a, b, salt=0):
    return (_hash(seed, a, b, salt) >> 11) / float(1 << 53)


def _smooth(t):
    return t * t * (3.0 - 2.0 * t)


def _smoothstep(lo, hi, v):
    if v <= lo:
        return 0.0
    if v >= hi:
        return 1.0
    return _smooth((v - lo) / (hi - lo))


def value_noise(seed, x, y, salt=0):
    """Smooth value noise in 0..1 on a unit lattice."""
    xi, yi = math.floor(x), math.floor(y)
    fx, fy = _smooth(x - xi), _smooth(y - yi)
    a = _rand01(seed, xi, yi, salt)
    b = _rand01(seed, xi + 1, yi, salt)
    c = _rand01(seed, xi, yi + 1, salt)
    d = _rand01(seed, xi + 1, yi + 1, salt)
    top = a + (b - a) * fx
    bot = c + (d - c) * fx
    return top + (bot - top) * fy


def fbm(seed, x, y, octaves=3, salt=0):
    total, amp, norm, f = 0.0, 1.0, 0.0, 1.0
    for o in range(octaves):
        total += amp * value_noise(seed, x * f, y * f, salt + o * 17)
        norm += amp
        amp *= 0.5
        f *= 2.0
    return total / norm


class _Chunk:
    __slots__ = ("trees", "ys")

    def __init__(self, trees):
        trees.sort(key=lambda t: t[1])
        self.trees = trees                    # [(x, y, variant)] sorted by y
        self.ys = [t[1] for t in trees]


class World:
    def __init__(self, seed=0):
        self.seed = int(seed)
        self.chunks = {}

    # ---- path / band --------------------------------------------------
    def path_y(self, x):
        """Centre line of the meadow band (smooth hills and slopes)."""
        n = fbm(self.seed, x / 330.0, 0.5, 2, salt=11)
        return (n - 0.5) * 2.0 * PATH_AMP * 2.6

    def half_width(self, x):
        """~8px narrow trail in deep forest up to ~55px in sunny clearings."""
        w = _smoothstep(0.40, 0.62, fbm(self.seed, x / 520.0, 3.5, 2, salt=23))
        return 7.0 + 23.0 * w

    @staticmethod
    def _clear(dy, hw):
        d = abs(dy) - hw
        if d <= 0:
            return 1.0
        if d >= FRINGE:
            return 0.0
        return 1.0 - _smooth(d / FRINGE)

    def clearing(self, x, y):
        """1 inside the band, smooth falloff over ~20px outside; 0 far away."""
        return self._clear(y - self.path_y(x), self.half_width(x))

    def ground_tile(self, tx, ty):
        c = self.clearing(tx * TILE + 8, ty * TILE + 8)
        c += (_rand01(self.seed, tx, ty, 7) - 0.5) * 0.12
        if c > 0.85:
            return "meadow"
        if c > 0.5:
            return "grass"
        if c > 0.2:
            return "edge"
        return "forest"

    # ---- chunks -------------------------------------------------------
    def _make_chunk(self, cx):
        s = self.seed
        trees = []
        gx0 = cx * CHUNK // CELL_W
        gx1 = ((cx + 1) * CHUNK - 1) // CELL_W
        rows = int(TREE_SPAN * 2 + PATH_AMP * 5.2) // CELL_H // 2 + 2
        for gx in range(gx0, gx1 + 1):
            for gy in range(-rows, rows + 1):
                x = gx * CELL_W + 3 + _rand01(s, gx, gy, 1) * (CELL_W - 6)
                if not cx * CHUNK <= x < (cx + 1) * CHUNK:
                    continue
                y = gy * CELL_H + 2 + _rand01(s, gx, gy, 2) * (CELL_H - 4)
                py, hw = self.path_y(x), self.half_width(x)
                dy = y - py
                if abs(dy) > TREE_SPAN:
                    continue
                d = abs(dy) - hw
                if dy > 0:
                    d -= FRONT_GAP    # front trees stand lower so their crowns don't bury the path
                if d <= 0:
                    continue          # inside the band: no trees
                dens = 0.75 + 0.25 * value_noise(s, x / 150.0, y / 150.0, 202)
                p = 0.95 * dens * (0.12 + 0.88 * _smoothstep(0.0, 45.0, d))
                if _rand01(s, gx, gy, 3) >= p:
                    continue
                trees.append((int(x), int(y), int(_rand01(s, gx, gy, 4) * NUM_VARIANTS)))
        return _Chunk(trees)

    def _chunk(self, cx):
        ch = self.chunks.get(cx)
        if ch is None:
            ch = self.chunks[cx] = self._make_chunk(cx)
        return ch

    def update(self, cam_x, cam_y=0):
        """Stream chunks around the camera centre (x only); drop far ones."""
        c = math.floor((cam_x + VIEW_W / 2) / CHUNK)
        for k in range(c - 2, c + 3):
            self._chunk(k)
        for k in [k for k in self.chunks if abs(k - c) > KEEP_RADIUS]:
            del self.chunks[k]

    # ---- queries ------------------------------------------------------
    def trees_in(self, rect):
        """Trees with trunk base inside rect (x, y, w, h), sorted by y
        (back to front). Pad the rect by the sprite size."""
        rx, ry, rw, rh = rect
        x0, y0, x1, y1 = rx, ry, rx + rw, ry + rh
        out = []
        for cx in range(math.floor(x0 / CHUNK), math.floor((x1 - 1) / CHUNK) + 1):
            ch = self._chunk(cx)
            for i in range(bisect_left(ch.ys, y0), bisect_left(ch.ys, y1)):
                t = ch.trees[i]
                if x0 <= t[0] < x1:
                    out.append(t)
        out.sort(key=lambda t: t[1])
        return out

    def foreground_in(self, x0, x1):
        """Sparse big silhouette pines for the bottom edge: [(x, variant)]
        sorted by x. Place them yourself at the bottom with parallax."""
        out = []
        for g in range(math.floor(x0 / FG_CELL) - 1, math.floor(x1 / FG_CELL) + 2):
            if _rand01(self.seed, g, 0, 31) >= 0.72:
                continue
            x = g * FG_CELL + 25 + _rand01(self.seed, g, 0, 32) * (FG_CELL - 50)
            if x0 <= x < x1:
                out.append((int(x), int(_rand01(self.seed, g, 0, 33) * NUM_FG_VARIANTS)))
        return out


class Camera:
    """Top-left world position of the 384x216 view. x follows tightly,
    y eases toward the path height under the player."""

    def __init__(self, x=0.0, y=0.0, stiffness_x=14.0, stiffness_y=3.0):
        self.x, self.y = float(x), float(y)
        self.kx, self.ky = stiffness_x, stiffness_y

    def snap(self, px, py):
        self.x, self.y = px - VIEW_W / 2, py - VIEW_H * CAM_Y_FRAC

    def follow(self, px, py, dt):
        self.x += (px - VIEW_W / 2 - self.x) * (1.0 - math.exp(-self.kx * dt))
        self.y += (py - VIEW_H * CAM_Y_FRAC - self.y) * (1.0 - math.exp(-self.ky * dt))
