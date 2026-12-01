"""Palette-strict ground and light shafts.

Everything is drawn with palette colours only. The ground is baked once per
world-anchored tile (meadow, shaded grass, dark forest floor, flowers, tree
shadows, the glow of sunlit groves). Each frame only the hazy sun shaft is
applied: pixels inside it move up the colour ramp (palette.RAMP) with ordered
dithering at the edges, so the output never leaves the palette.
"""
import numpy as np
import pygame
from . import palette as P
from .world import SUN_U

W, H = 322, 182   # render canvas: the 320x180 view plus a 2px margin for sub-pixel scrolling
CELL = 8   # world-aligned grid for clearing sampling
GT = 64    # ground tile size (baked once per tile)

BAYER4 = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], np.float32) / 16.0 + 1 / 32


def _pack(c):
    return (c[0] << 16) | (c[1] << 8) | c[2]


def _hash(a, b, salt):
    """Integer hash of int64 arrays -> float 0..1."""
    h = (a * 374761393 + b * 668265263 + salt * 1442695041) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    h ^= h >> 16
    return h.astype(np.float32) / 4294967296.0


def _vnoise(x, y, scale, salt):
    """Smooth value noise on int64 world coords (arrays) -> 0..1."""
    fx, fy = x / scale, y / scale
    ix, iy = np.floor(fx).astype(np.int64), np.floor(fy).astype(np.int64)
    tx, ty = fx - ix, fy - iy
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
    a, b = _hash(ix, iy, salt), _hash(ix + 1, iy, salt)
    c, d = _hash(ix, iy + 1, salt), _hash(ix + 1, iy + 1, salt)
    return (a + (b - a) * tx) * (1 - ty) + (c + (d - c) * tx) * ty


class Lighting:
    def __init__(self, shadow_shapes=None):
        self.ramp = np.array([_pack(c) for c in P.RAMP], np.int64)
        order = np.argsort(self.ramp)
        self.sorted_keys = self.ramp[order]
        self.sorted_idx = order.astype(np.int32)

        yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
        self.xx, self.yy = xx.T, yy.T  # surfarray is (x, y)
        self.bayer = np.tile(BAYER4, (H // 4 + 1, W // 4 + 1))[:H, :W].T
        self.u0 = self.xx - SUN_U * self.yy
        self.shaft_fade = np.clip(1.15 - self.yy / 105.0, 0, 1)   # strongest at the top, gone by the meadow
        self.clear_cache = {}
        self.tiles = {}
        self.shadow_shapes = shadow_shapes or [[]]
        self.tile_bayer = np.tile(BAYER4, (GT // 4, GT // 4)).T
        self.tile_shadow = pygame.Surface((GT, GT), 0, 32)

    # ---------------------------------------------------------------- fields
    def _clear_val(self, world, cx, cy):
        k = (cx, cy)
        v = self.clear_cache.get(k)
        if v is None:
            x, y = cx * CELL + CELL / 2, cy * CELL + CELL / 2
            v = (world.clearing(x, y), world.sun(x, y))
            if len(self.clear_cache) > 60000:
                self.clear_cache.clear()
            self.clear_cache[k] = v
        return v

    def _field(self, world, cx0, cy0, gw, gh, which):
        """Cell values bilinear upsampled to pixels; [k, l] is world pixel (cx0*CELL+4+k, cy0*CELL+4+l)."""
        g = np.empty((gw, gh), np.float32)
        for i in range(gw):
            for j in range(gh):
                g[i, j] = self._clear_val(world, cx0 + i, cy0 + j)[which]
        t = np.arange(CELL, dtype=np.float32) / CELL
        a, b = np.repeat(g[:-1], CELL, 0), np.repeat(g[1:], CELL, 0)
        g = a + (b - a) * np.tile(t, gw - 1)[:, None]
        a, b = np.repeat(g[:, :-1], CELL, 1), np.repeat(g[:, 1:], CELL, 1)
        return a + (b - a) * np.tile(t, gh - 1)[None, :]

    # ---------------------------------------------------------------- ground
    def _ground_tile(self, world, bx, by):
        X, Y = bx * GT, by * GT
        cx0, cy0 = X // CELL - 1, Y // CELL - 1
        n = GT // CELL + 2
        c = self._field(world, cx0, cy0, n, n, 0)[4:4 + GT, 4:4 + GT]
        sun = self._field(world, cx0, cy0, n, n, 1)[4:4 + GT, 4:4 + GT]
        wx = (X + np.arange(GT, dtype=np.int64))[:, None] + np.zeros((1, GT), np.int64)
        wy = (Y + np.arange(GT, dtype=np.int64))[None, :] + np.zeros((GT, 1), np.int64)
        # ragged meadow edge
        c = c + (_hash(wx // 3, wy // 2, 5) - 0.5) * 0.2
        cc = np.clip(c, 0, 1)
        # mottled grass: soft blotches plus short dashes along the slope
        # big soft blotches, stretched along the slope like brushed grass
        sx = wx * 0.96 + wy * 0.27
        sy = wy - wx * 0.27
        blot = _vnoise(sx, sy * 2.0, 9.0, 3) * 0.6 + _vnoise(sx, sy * 2.0, 22.0, 4) * 0.4
        tex = (blot - 0.5) * 2.6 + (_hash(wx // 2, wy, 13) - 0.5) * 0.35
        # ramp index: 1 forest floor .. 8 sunlit meadow (Y1), sunlit groves glow
        g = 0.6 + cc ** 1.15 * (5.4 + 2.6 * sun) + tex * np.clip(cc * 1.5, 0.15, 1.0) + sun * 1.4 * (1 - cc)
        # tree shadows (cast toward the lower right), checker-dithered
        sh = self.tile_shadow
        sh.fill((0, 0, 0))
        shapes = self.shadow_shapes
        for t in world.trees_in((X - 56, Y - 26, GT + 64, GT + 30)):
            x, y, v = t[0], t[1], t[2]
            pygame.draw.polygon(sh, (255, 0, 0), [(x - X + px, y - Y + py) for px, py in shapes[v % len(shapes)]])
        m = pygame.surfarray.pixels_red(sh) > 0
        g = g - m * 1.6
        idx = np.clip(np.floor(g + self.tile_bayer - 0.5), 0, 8).astype(np.int64)
        col = self.ramp[idx]
        # misty, cool shaded grass on the slope below the meadow (checkered like the painting)
        mist = (c > 0.3) & (c < 0.55) & ((wx + wy) % 2 == 0) & (blot > 0.64) & ~m
        col = np.where(mist, _pack(P.MIST), col)
        # flowers and sun-specks in the meadow
        fl = _hash(wx, wy, 21)
        col = np.where((fl < 0.005) & (c > 0.72) & (sun > 0.3), _pack(P.FLOWER), col)
        col = np.where((fl > 0.996) & (c > 0.6) & (sun > 0.3), _pack(P.Y2), col)
        tile = pygame.Surface((GT, GT), 0, 32)
        out = pygame.surfarray.pixels2d(tile)
        out[...] = col
        del out
        return tile

    def draw_ground(self, target, world, cam_x, cam_y):
        if len(self.tiles) > 500:
            self.tiles.clear()
        for by in range(cam_y // GT, (cam_y + H - 1) // GT + 1):
            for bx in range(cam_x // GT, (cam_x + W - 1) // GT + 1):
                t = self.tiles.get((bx, by))
                if t is None:
                    t = self.tiles[(bx, by)] = self._ground_tile(world, bx, by)
                target.blit(t, (bx * GT - cam_x, by * GT - cam_y))

    # ---------------------------------------------------------------- contact shadow
    def shade(self, surf, cx, cy, rx, ry, steps=2):
        """Darken an ellipse (centre cx, cy; radii rx, ry) of a drawn surface down the
        colour ramp, e.g. the shadow under the walker's feet. Stays palette-strict."""
        x0, y0 = max(0, cx - rx), max(0, cy - ry)
        x1, y1 = min(surf.get_width(), cx + rx + 1), min(surf.get_height(), cy + ry + 1)
        if x0 >= x1 or y0 >= y1:
            return
        px = pygame.surfarray.pixels2d(surf)
        reg = px[x0:x1, y0:y1]
        gx, gy = np.mgrid[x0:x1, y0:y1]
        inside = ((gx - cx) / (rx + 0.5)) ** 2 + ((gy - cy) / (ry + 0.5)) ** 2 <= 1.0
        packed = reg.astype(np.int64) & 0xFFFFFF
        pos = np.clip(np.searchsorted(self.sorted_keys, packed), 0, len(self.sorted_keys) - 1)
        known = (self.sorted_keys[pos] == packed) & inside
        ni = np.clip(self.sorted_idx[pos] - steps, 0, len(P.RAMP) - 1)
        reg[...] = np.where(known, self.ramp[ni] | (reg.astype(np.int64) & ~0xFFFFFF), reg).astype(reg.dtype)
        del reg, px

    # ---------------------------------------------------------------- shaft
    def apply(self, surf, world, cam_x, cam_y, t):
        """The hazy sun shaft beside each sunlit grove, pouring down-right from the top."""
        uc = cam_x - SUN_U * cam_y + W / 2
        center = world.sun_center(uc) + 108.0 + np.sin(t * 0.3) * 2.0
        u = self.u0 + (cam_x - SUN_U * cam_y) - center
        inside = (np.abs(u) < 30.0) * self.shaft_fade
        if inside.max() <= 0:
            return
        px = pygame.surfarray.pixels2d(surf)
        packed = px.astype(np.int64) & 0xFFFFFF
        pos = np.searchsorted(self.sorted_keys, packed)
        pos = np.clip(pos, 0, len(self.sorted_keys) - 1)
        known = self.sorted_keys[pos] == packed
        ri = self.sorted_idx[pos]
        amt = np.where(ri <= 5, 2.0, 1.0) * np.minimum(inside * 1.6, 1.0)
        ni = np.clip(ri + np.floor(amt + self.bayer - 0.5).astype(np.int32), 0, len(P.RAMP) - 1)
        out = self.ramp[ni]
        px[...] = np.where(known & (inside > 0), out | (px.astype(np.int64) & ~0xFFFFFF), px).astype(px.dtype)
        del px
