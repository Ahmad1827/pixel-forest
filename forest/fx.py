"""World effects drawn at screen resolution so they move smoothly:
footstep grass flecks, dust motes in the sunlight, swaying grass tufts that bend
around the walker and hide his feet, and his soft contact shadow."""
import math
import random

import pygame

from . import palette as P
from .world import _rand01


class Flecks:
    """Bits of grass kicked up behind each footstep; they arc and fall back."""

    def __init__(self):
        self.items = []
        self.rng = random.Random(3)

    def kick(self, x, y, d, lit):
        cols = (P.Y1, P.M2, P.Y2) if lit else (P.M2, P.M1, P.D4)
        for _ in range(3):
            r = self.rng.random
            self.items.append([x - d * (1 + r() * 2), y - 0.5, -d * (8 + r() * 16), -(14 + r() * 18),
                               0.0, 0.35 + r() * 0.25, cols[int(r() * 3)], y])

    def burst(self, x, y, lit, n=8, power=1.0):
        """A ring of grass and dust thrown out sideways, e.g. on landing."""
        cols = (P.Y1, P.M2, P.Y2) if lit else (P.M2, P.M1, P.D4)
        for i in range(n):
            r = self.rng.random
            d = -1 if i % 2 else 1
            self.items.append([x + d * r() * 2, y - 0.5, d * (12 + r() * 26) * power, -(10 + r() * 22) * power,
                               0.0, 0.3 + r() * 0.3, cols[int(r() * 3)], y])

    def update(self, dt):
        for p in self.items:
            p[0] += p[2] * dt
            p[1] += p[3] * dt
            p[3] += 110 * dt
            p[4] += dt
            if p[1] > p[7]:
                p[1], p[3], p[2] = p[7], 0.0, p[2] * 0.4   # land on the grass
        self.items = [p for p in self.items if p[4] < p[5]]

    def draw(self, win, to_screen, s):
        for p in self.items:
            sx, sy = to_screen(p[0], p[1])
            win.fill(p[6], (sx, sy, s, s))


class Motes:
    """Dust and pollen drifting in the light: only visible where the sun reaches."""

    def __init__(self, n=46):
        rng = random.Random(11)
        self.items = [[rng.random() * 340, rng.random() * 190, rng.random() * 6.28, 0.5 + rng.random()] for _ in range(n)]

    def draw(self, win, world, cam_x, cam_y, t, to_screen, s):
        for m in self.items:
            # screen-space wrap with slow drift up and right, plus a lazy wobble
            u = (m[0] + t * 3.0 * m[3] - cam_x * 0.15) % 340 - 10
            v = (m[1] - t * 1.6 * m[3]) % 190 - 5
            wx, wy = cam_x + u + math.sin(t * 0.7 + m[2]) * 3, cam_y + v
            sun = world.sun(wx, wy + 40)
            tw = 0.5 + 0.5 * math.sin(t * 2.1 * m[3] + m[2])
            if sun * tw < 0.25:
                continue
            sx, sy = to_screen(wx, wy)
            win.fill(P.Y2 if sun * tw > 0.55 else P.Y1, (sx, sy, s, s))


class Tufts:
    """Grass clumps across the sunny band. They sway with the wind, bend away from
    the walker as he passes, and are depth-sorted with him so they cover his feet."""

    CELL = 5

    def __init__(self, sprites_):
        self.spr = sprites_
        self.cache = {}

    def _cell(self, world, g):
        c = self.cache.get(g)
        if c is None:
            if len(self.cache) > 4000:
                self.cache.clear()
            out = []
            s = world.seed
            for k in range(3):
                x = g * self.CELL + _rand01(s, g, k, 71) * self.CELL
                hw = world.half_width(x)
                y = world.path_y(x) + (_rand01(s, g, k, 72) - 0.5) * 2.0 * hw * 0.9
                if _rand01(s, g, k, 73) < 0.35:
                    continue
                tone = 0 if world.sun(x, y) > 0.35 else 1
                out.append((x, y, tone, int(_rand01(s, g, k, 74) * 3)))
            c = self.cache[g] = out
        return c

    def visible(self, world, cam_x, view_w):
        g0, g1 = int(cam_x // self.CELL) - 2, int((cam_x + view_w) // self.CELL) + 2
        out = []
        for g in range(g0, g1):
            out.extend(self._cell(world, g))
        return out

    def draw(self, win, tufts, player, t, to_screen, big, front):
        for (x, y, tone, v) in tufts:
            if (y > player.y) != front:
                continue
            bend = int(round(math.sin(t * 1.4 + x * 0.09) * 0.75))
            dx, dy = x - player.x, y - player.y
            if abs(dx) < 5 and abs(dy) < 5 and not player.lying_down and player.z < 3:
                bend = 1 if dx > 0 else -1                 # pushed aside by his legs
            img = big(self.spr[(tone, bend, v)])
            sx, sy = to_screen(x - 3, y - 5)
            win.blit(img, (sx, sy))


def build_shadows():
    """Soft two-tone contact shadows (game-pixel ellipses), stretched toward the
    lower right because the sun is in the upper left. Keys: 'stand', 'lie'."""
    out = {}
    for name, (w, h) in (("stand", (11, 4)), ("lie", (20, 5))):
        s = pygame.Surface((w, h), pygame.SRCALPHA)
        for y in range(h):
            for x in range(w):
                d = ((x - w / 2 + 0.5 - w * 0.08) / (w / 2)) ** 2 + ((y - h / 2 + 0.5) / (h / 2)) ** 2
                if d <= 0.45:
                    s.set_at((x, y), (*P.BG0, 150))
                elif d <= 1.0:
                    s.set_at((x, y), (*P.BG0, 80))
        out[name] = s
    return out
