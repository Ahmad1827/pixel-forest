"""Endless side-view forest: a winding meadow path across an x-infinite world.

Pure Python, no numpy. Everything is deterministic per (seed, x, y), so a
chunk that is dropped and regenerated later is identical.
"""
import math
from bisect import bisect_left

VIEW_W, VIEW_H = 320, 180
CHUNK = 128          # world pixels of x per chunk (chunks span all y)
CELL_W, CELL_H = 17, 15   # tree jitter-grid cell (rows of trees)
TILE = 16
KEEP_RADIUS = 3      # chunks further than this (in x) from the camera are dropped
NUM_VARIANTS = 6
NUM_FG_VARIANTS = 4
TREE_SPAN = 300      # trees exist within path_y +- TREE_SPAN
SLOPE = 0.27         # the meadow runs diagonally down to the right
PATH_AMP = 16.0      # gentle wobble on top of the slope
FRINGE = 6.0         # sharp meadow edge above the band
LOW_GRASS = 60.0     # grass fades to forest floor over this distance below the band
FG_CELL = 58         # foreground silhouette grid
CAM_Y_FRAC = 0.62
FRONT_GAP = 125.0     # open (shaded) grass below the band before the lower forest starts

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


SUN_U = 1.3          # sunlight and shafts run along u = x - SUN_U * y
SUN_PERIOD = 560.0   # a sunlit grove every ~this many u units
SUN_U0 = -30.0       # puts the first grove in the top-left of the opening view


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
        """Centre line of the meadow band: a steady downhill diagonal with a soft wobble."""
        n = fbm(self.seed, x / 260.0, 0.5, 2, salt=11)
        return SLOPE * x + (n - 0.5) * 2.0 * PATH_AMP

    def half_width(self, x):
        """Half height of the sunny band (~14..24px)."""
        w = fbm(self.seed, x / 300.0, 3.5, 2, salt=23)
        return 9.0 + 9.0 * _smoothstep(0.3, 0.7, w)

    @staticmethod
    def _clear(dy, hw):
        if -hw <= dy <= hw:
            return 1.0
        if dy < 0:
            d = -dy - hw
            return 0.0 if d >= FRINGE else 1.0 - _smooth(d / FRINGE)
        d = dy - hw
        if d >= LOW_GRASS:
            return 0.0
        return 0.5 * (1.0 - _smooth(d / LOW_GRASS))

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

    # ---- sunlight -----------------------------------------------------
    def sun_center(self, u):
        """u-centre of the sunlit grove nearest to u."""
        k = math.floor((u - SUN_U0) / SUN_PERIOD + 0.5)
        return SUN_U0 + k * SUN_PERIOD + (_rand01(self.seed, k, 0, 41) - 0.5) * 120.0 * (k != 0)

    def sun(self, x, y):
        """0..1: how much the sunlit grove lights this spot."""
        u = x - SUN_U * y
        return 1.0 - _smoothstep(30.0, 110.0, abs(u - self.sun_center(u)))

    # ---- chunks -------------------------------------------------------
    def _make_chunk(self, cx):
        s = self.seed
        trees = []
        gx0 = cx * CHUNK // CELL_W
        gx1 = ((cx + 1) * CHUNK - 1) // CELL_W
        mid = int(SLOPE * (cx + 0.5) * CHUNK) // CELL_H
        rows = int(TREE_SPAN + PATH_AMP * 2 + SLOPE * CHUNK) // CELL_H + 2
        for gx in range(gx0, gx1 + 1):
            for gy in range(mid - rows, mid + rows + 1):
                x = gx * CELL_W + 3 + _rand01(s, gx, gy, 1) * (CELL_W - 6)
                if not cx * CHUNK <= x < (cx + 1) * CHUNK:
                    continue
                y = gy * CELL_H + 2 + _rand01(s, gx, gy, 2) * (CELL_H - 4)
                py, hw = self.path_y(x), self.half_width(x)
                dy = y - py
                if abs(dy) > TREE_SPAN:
                    continue
                dens = 0.8 + 0.2 * value_noise(s, x / 150.0, y / 150.0, 202)
                if dy < 0:
                    d = -dy - hw + 3      # back forest: packed right up to the meadow edge
                    if d <= 0:
                        continue
                    p = dens * (0.75 - 0.35 * _smoothstep(10.0, 90.0, d))
                    tone = 4.0 - d / 20.0
                    size = 3.6 - d / 26.0          # perspective: far rows are smaller
                else:
                    d = dy - hw - FRONT_GAP
                    if d <= -FRONT_GAP + 6:
                        continue          # the sunny band itself stays open
                    # open shaded grass with a few strays, then the dense lower forest
                    p = 0.0 if d <= 0 else dens * (0.2 + 0.75 * _smoothstep(0.0, 30.0, d))
                    tone = 2.2 - d / 50.0
                    size = 5.5
                if _rand01(s, gx, gy, 3) >= p:
                    continue
                sun = self.sun(x, y) * (1.0 if dy < 0 else 0.35)
                tone += sun * 3.0 + (_rand01(s, gx, gy, 5) - 0.5) * 0.9
                rim = 0
                if sun > 0.35 and _rand01(s, gx, gy, 6) < 0.3:
                    tone, rim = 1 + (_rand01(s, gx, gy, 7) < 0.4), 1   # backlit dark tree with a bright rim
                tone = min(7, max(1, int(round(tone))))
                v = min(NUM_VARIANTS - 1, max(0, int(size + (_rand01(s, gx, gy, 4) - 0.5) * 2.2)))
                trees.append((int(x), int(y), v, tone, rim))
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
            if _rand01(self.seed, g, 0, 31) >= 0.85:
                continue
            x = g * FG_CELL + 8 + _rand01(self.seed, g, 0, 32) * (FG_CELL - 16)
            if x0 <= x < x1:
                out.append((int(x), int(_rand01(self.seed, g, 0, 33) * NUM_FG_VARIANTS)))
        return out


class Camera:
    """Top-left world position of the 320x180 view (fractional). It eases after the
    player, so it glides at walking speed while he moves through the world."""

    def __init__(self, x=0.0, y=0.0, stiffness_x=4.0, stiffness_y=4.0):
        self.x, self.y = float(x), float(y)
        self.kx, self.ky = stiffness_x, stiffness_y

    def snap(self, px, py):
        self.x = px - VIEW_W / 2
        self.y = py - VIEW_H * CAM_Y_FRAC

    def follow(self, px, py, dt):
        self.x += (px - VIEW_W / 2 - self.x) * (1.0 - math.exp(-self.kx * dt))
        self.y += (py - VIEW_H * CAM_Y_FRAC - self.y) * (1.0 - math.exp(-self.ky * dt))
