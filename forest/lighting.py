"""Palette-strict lighting.

The scene is drawn with palette colours only. Lighting then works on palette
*indices*: each pixel's colour is looked up in its ramp (forest/palette.RAMPS)
and moved up/down that ramp by a dithered light value. Output therefore never
contains a colour outside the palette, and gradients become ordered dithering,
like hand-made pixel art.

Light = canopy shade (from world.clearing) + diagonal sun shafts + vignette.
"""
import numpy as np
import pygame
from . import palette as P

W, H = 384, 216
CELL = 8  # world-aligned grid for clearing sampling

BAYER4 = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], np.float32) / 16.0 + 1 / 32


def _pack(c):
    return (c[0] << 16) | (c[1] << 8) | c[2]


class Lighting:
    def __init__(self):
        # palette tables
        keys, ramp_id, pos = [], [], []
        seen = set()
        for ri, ramp in enumerate(P.RAMPS):
            for pi, c in enumerate(ramp):
                k = _pack(c)
                if k in seen:
                    continue
                seen.add(k)
                keys.append(k); ramp_id.append(ri); pos.append(pi)
        order = np.argsort(keys)
        self.keys = np.array(keys, np.int64)[order]
        self.k_ramp = np.array(ramp_id, np.int32)[order]
        self.k_pos = np.array(pos, np.int32)[order]
        self.ramp_len = np.array([len(r) for r in P.RAMPS], np.int32)
        maxlen = self.ramp_len.max()
        # ramp table of packed colours, [ramp, pos]
        self.ramp_tab = np.zeros((len(P.RAMPS), maxlen), np.int64)
        for ri, ramp in enumerate(P.RAMPS):
            for pi in range(maxlen):
                self.ramp_tab[ri, pi] = _pack(ramp[min(pi, len(ramp) - 1)])

        yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
        self.xx, self.yy = xx.T, yy.T  # surfarray is (x, y)
        self.bayer = np.tile(BAYER4, (H // 4 + 1, W // 4 + 1))[:H, :W].T
        # vignette (negative light toward edges)
        dx = (self.xx - W / 2) / (W * 0.58)
        dy = (self.yy - H / 2) / (H * 0.58)
        d = np.sqrt(dx * dx + dy * dy)
        self.vignette = -np.clip((d - 0.62) * 3.2, 0, 2.2)
        self.clear_cache = {}

    # ---------------------------------------------------------------- pieces
    def _rays(self, cam_x, cam_y, t):
        """Diagonal sun shafts from the upper left. Anchored loosely to the world
        (parallax 0.6) so they slide past as you walk, plus a slow sway."""
        slope = 0.6
        u = (self.xx + cam_x * 0.6) - (self.yy + cam_y * 0.6) * slope
        u = u + np.sin(t * 0.25) * 6
        # a few band frequencies mixed => irregular shaft widths
        b = (np.sin(u * 0.021) * 0.55 + np.sin(u * 0.047 + 1.3) * 0.3 + np.sin(u * 0.009 + 4.0) * 0.4)
        shafts = np.clip((b - 0.45) * 3.0, 0, 1.0)
        fade = 1.0 - 0.35 * (self.yy / H)
        return shafts * fade * 1.6

    def _clear_val(self, world, cx, cy, lit=False):
        k = (cx, cy, lit)
        v = self.clear_cache.get(k)
        if v is None:
            x, y = cx * CELL + CELL / 2, cy * CELL + CELL / 2
            v = world.clearing(x, y)
            if lit:
                # sun comes from the upper left, so trees standing behind (above) the
                # meadow catch light well beyond its edge; trees below stay shaded
                v = max(v, 0.95 * world.clearing(x + 10, y + 22), 0.8 * world.clearing(x + 22, y + 50),
                        0.55 * world.clearing(x + 34, y + 84), 0.3 * world.clearing(x + 48, y + 120))
            if len(self.clear_cache) > 60000:
                self.clear_cache.clear()
            self.clear_cache[k] = v
        return v

    def _canopy(self, world, cam_x, cam_y, lit=False):
        """Light level from canopy: -1.6 deep forest .. +0.9 open clearing, bilinear upsampled."""
        cx0 = int(cam_x // CELL) - 1
        cy0 = int(cam_y // CELL) - 1
        gw = W // CELL + 4
        gh = H // CELL + 4
        g = np.empty((gw, gh), np.float32)
        for i in range(gw):
            for j in range(gh):
                g[i, j] = self._clear_val(world, cx0 + i, cy0 + j, lit)
        # bilinear sample at pixel centres
        fx = (self.xx + cam_x) / CELL - 0.5 - cx0
        fy = (self.yy + cam_y) / CELL - 0.5 - cy0
        ix = np.clip(fx.astype(np.int32), 0, gw - 2)
        iy = np.clip(fy.astype(np.int32), 0, gh - 2)
        tx = np.clip(fx - ix, 0, 1)
        ty = np.clip(fy - iy, 0, 1)
        a = g[ix, iy] * (1 - tx) + g[ix + 1, iy] * tx
        b = g[ix, iy + 1] * (1 - tx) + g[ix + 1, iy + 1] * tx
        return a * (1 - ty) + b * ty

    def clearing_field(self, world, cam_x, cam_y):
        """Per-pixel clearing value (0..1) for this frame, cached by camera position."""
        key = (cam_x, cam_y)
        if getattr(self, "_cf_key", None) != key:
            self._cf_key = key
            self._cf = self._canopy(world, cam_x, cam_y)
        return self._cf

    def ground_mix(self, layers, world, cam_x, cam_y, target):
        """Blend ground layers [forest, grass, meadow] per pixel with ordered dithering."""
        c = self.clearing_field(world, cam_x, cam_y)
        # world-anchored bayer so the dither pattern doesn't crawl when the camera moves
        b = np.roll(np.roll(self.bayer, -(cam_x % 4), 0), -(cam_y % 4), 1) - 0.5
        v = c + b * 0.3
        f, g, m = (pygame.surfarray.pixels2d(l) for l in layers)
        out = pygame.surfarray.pixels2d(target)
        out[...] = np.where(v < 0.3, f, np.where(v < 0.72, g, m))
        del f, g, m, out

    # ---------------------------------------------------------------- apply
    def apply(self, surf, world, cam_x, cam_y, t, ground_only_mask=None):
        light = self._canopy(world, cam_x, cam_y, True) * 2.4 - 2.1 + self._rays(cam_x, cam_y, t) + self.vignette
        # dithered integer ramp steps
        step = np.floor(light + self.bayer).astype(np.int32)

        px = pygame.surfarray.pixels2d(surf)
        packed = px.astype(np.int64) & 0xFFFFFF
        idx = np.searchsorted(self.keys, packed)
        idx = np.clip(idx, 0, len(self.keys) - 1)
        known = self.keys[idx] == packed
        ramp = self.k_ramp[idx]
        pos = self.k_pos[idx] + step
        pos = np.clip(pos, 0, self.ramp_len[ramp] - 1)
        out = self.ramp_tab[ramp, pos]
        alpha = px.astype(np.int64) & ~0xFFFFFF
        px[...] = np.where(known, (out | alpha), px).astype(px.dtype)
        del px
