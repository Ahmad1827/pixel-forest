"""Endless seeded forest: chunk streaming, clearings, trees, collision, camera.

Pure Python, no numpy. Everything is deterministic per (seed, x, y), so a
chunk that is dropped and regenerated later is identical.
"""
import math

VIEW_W, VIEW_H = 384, 216
CHUNK = 128          # world pixels per chunk side
CELL = 32            # tree jitter-grid cell (4x4 cells per chunk)
TILE = 16
KEEP_RADIUS = 3      # chunks further than this from the camera are dropped
NUM_VARIANTS = 4
TRUNK_RX, TRUNK_RY = 3.0, 2.0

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
    __slots__ = ("trees", "cells")

    def __init__(self, trees, cells):
        self.trees = trees      # [(x, y, variant)] sorted by y
        self.cells = cells      # {(gx, gy): (x, y, variant)}


class World:
    def __init__(self, seed=0):
        self.seed = int(seed)
        self.chunks = {}
        self._cs = (0, 0)

    # ---- fields -------------------------------------------------------
    def clearing(self, x, y):
        """0 = deep forest, 1 = open clearing; smooth."""
        n = fbm(self.seed, x / 320.0, y / 320.0, 3, salt=101)
        # fbm clusters near 0.5; steep smoothstep gives crisp-ish clearings
        return _smoothstep(0.50, 0.64, n)

    def _density(self, x, y):
        return 0.75 + 0.25 * value_noise(self.seed, x / 150.0, y / 150.0, 202)

    def ground_tile(self, tx, ty):
        c = self.clearing(tx * TILE + 8, ty * TILE + 8)
        c += (_rand01(self.seed, tx, ty, 7) - 0.5) * 0.12   # dithered borders
        if c > 0.80:
            return "meadow"
        if c > 0.45:
            return "grass"
        if c > 0.22:
            return "edge"
        return "forest"

    # ---- chunks -------------------------------------------------------
    def _make_chunk(self, cx, cy):
        s = self.seed
        trees, cells = [], {}
        per = CHUNK // CELL
        for j in range(per):
            for i in range(per):
                gx, gy = cx * per + i, cy * per + j
                x = gx * CELL + 6 + _rand01(s, gx, gy, 1) * (CELL - 12)
                y = gy * CELL + 6 + _rand01(s, gx, gy, 2) * (CELL - 12)
                c = self.clearing(x, y)
                p = 0.93 * self._density(x, y) * (1.0 - _smoothstep(0.04, 0.28, c))
                if _rand01(s, gx, gy, 3) >= p:
                    continue
                v = int(_rand01(s, gx, gy, 4) * NUM_VARIANTS)
                t = (int(x), int(y), v)
                trees.append(t)
                cells[(gx, gy)] = t
        trees.sort(key=lambda t: t[1])
        return _Chunk(trees, cells)

    def _chunk(self, cx, cy):
        ch = self.chunks.get((cx, cy))
        if ch is None:
            ch = self.chunks[(cx, cy)] = self._make_chunk(cx, cy)
        return ch

    def update(self, cam_x, cam_y):
        """Stream chunks around the camera centre; drop far ones."""
        mx, my = cam_x + VIEW_W / 2, cam_y + VIEW_H / 2
        ccx, ccy = math.floor(mx / CHUNK), math.floor(my / CHUNK)
        for cy in range(ccy - 2, ccy + 3):
            for cx in range(ccx - 2, ccx + 3):
                self._chunk(cx, cy)
        for k in [k for k in self.chunks
                  if max(abs(k[0] - ccx), abs(k[1] - ccy)) > KEEP_RADIUS]:
            del self.chunks[k]

    # ---- queries ------------------------------------------------------
    def trees_in(self, rect):
        """Trees with trunk base inside rect (x, y, w, h or pygame.Rect),
        sorted by y for depth ordering. Pad the rect by the sprite size."""
        rx, ry, rw, rh = rect
        x0, y0, x1, y1 = rx, ry, rx + rw, ry + rh
        out = []
        for cy in range(math.floor(y0 / CHUNK), math.floor((y1 - 1) / CHUNK) + 1):
            for cx in range(math.floor(x0 / CHUNK), math.floor((x1 - 1) / CHUNK) + 1):
                for t in self._chunk(cx, cy).trees:
                    if x0 <= t[0] < x1 and y0 <= t[1] < y1:
                        out.append(t)
        out.sort(key=lambda t: t[1])
        return out

    def blocked(self, x, y):
        """True if (x, y) lies on a tree trunk base."""
        per = CHUNK // CELL
        gx0, gy0 = math.floor(x / CELL), math.floor(y / CELL)
        for gy in range(gy0 - 1, gy0 + 2):
            for gx in range(gx0 - 1, gx0 + 2):
                t = self._chunk(gx // per, gy // per).cells.get((gx, gy))
                if t:
                    dx, dy = (x - t[0]) / TRUNK_RX, (y - t[1]) / TRUNK_RY
                    if dx * dx + dy * dy <= 1.0:
                        return True
        return False


class Camera:
    """Top-left world position of the 384x216 view, smoothly following."""

    def __init__(self, x=0.0, y=0.0, stiffness=6.0):
        self.x, self.y = float(x), float(y)
        self.stiffness = stiffness

    def snap(self, px, py):
        self.x, self.y = px - VIEW_W / 2, py - VIEW_H / 2

    def follow(self, px, py, dt):
        k = 1.0 - math.exp(-self.stiffness * dt)
        self.x += (px - VIEW_W / 2 - self.x) * k
        self.y += (py - VIEW_H / 2 - self.y) * k
