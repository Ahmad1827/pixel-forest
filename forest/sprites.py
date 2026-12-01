"""Procedural pixel sprites. Hard pixels only, colours from forest.palette."""
import math
import random

import pygame

from . import palette as P

BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def _surf(w, h):
    return pygame.Surface((w, h), pygame.SRCALPHA)


def _px(s, x, y, c):
    if 0 <= x < s.get_width() and 0 <= y < s.get_height():
        s.set_at((x, y), c)


# ---------------------------------------------------------------- trees
# front-facing drooping pines, sun upper-left: left lit, right dark.

def _pick(ramp, v, x, y):
    """v 0 (lit) .. 1 (dark) -> ramp colour with checker dither between bands."""
    n = len(ramp)
    f = min(max(v, 0.0), 0.999) * (n - 1)
    i = int(f)
    if (f - i) > 0.5 and (x + y) % 2 == 0:
        i += 1
    elif (f - i) > 0.3 and (x + y) % 2 == 0 and (x // 2) % 2 == 0:
        i += 1
    return ramp[min(i, n - 1)]


def _pine(w, h, tiers, trunk_h, seed, ramp, speckle):
    rng = random.Random(seed)
    s = _surf(w, h)
    cx = w // 2
    fh = h - trunk_h
    step = fh / (tiers + 0.9)
    droop = max(2, int(step * 0.4))
    if trunk_h:
        for y in range(fh - droop - 2, h):
            for x in range(cx - 1, cx + 2):
                _px(s, x, y, ramp[-1] if x > cx - 1 else ramp[-2])
    for i in range(tiers):
        y0 = int(i * step)
        y1 = int(y0 + step * 1.55)
        if i == tiers - 1:
            y1 = fh - droop - 1
        hw = (w / 2 - 1) * (0.38 + 0.62 * (i + 1) / tiers)
        waist = 0.3 if i else 0.0
        for x in range(int(cx - hw), int(cx + hw) + 1):
            u = (x - cx) / hw
            au = abs(u)
            if i == 0:
                top = y0 + au * (y1 - y0) * 0.9
            else:
                top = y0 + max(0.0, au - waist) / (1 - waist) * (y1 - y0) * 0.45
            bot = y1 + droop * au ** 1.4 + (rng.choice((0, 1, 2, 3)) if au > 0.3 and x % 2 == 0 else rng.choice((0, 1)))
            for y in range(int(top), int(bot) + 1):
                t = (y - top) / max(1.0, (bot - top))
                v = 0.30 + 0.38 * u + 0.30 * t
                if y >= bot - 1:
                    v += 0.3
                elif y <= top + 1 and i:
                    v -= 0.12
                if rng.random() < 0.05:
                    v += 0.2 * rng.choice((-1, 1))
                _px(s, x, y, _pick(ramp, v, x, y))
            if speckle and u < -0.15 and rng.random() < 0.6:
                _px(s, x - rng.choice((0, 0, 1)), int(top) + rng.randrange(0, 4), speckle[rng.randrange(len(speckle))])
    if speckle:
        _px(s, cx, 0, speckle[-1])
    return s


def build_trees():
    ramp = [P.LIGHT, P.LEAF, P.MID, P.DARK]
    sp = [P.LIGHT, P.SUN]
    specs = [(26, 46, 4, 5, 1), (32, 58, 5, 6, 2), (38, 68, 6, 7, 3), (44, 80, 6, 8, 4)]
    return [_pine(w, h, n, tr, sd, ramp, sp) for (w, h, n, tr, sd) in specs]


def build_foreground():
    ramp = [P.DEEP, P.DEEP, P.INK]
    specs = [(54, 76, 6, 0, 11), (70, 100, 7, 0, 12), (84, 120, 8, 0, 13)]
    return [_pine(w, h, n, tr, sd, ramp, None) for (w, h, n, tr, sd) in specs]


# --------------------------------------------------------------- ground
def _tile(base, alt, rng, specks=(), n_specks=0, dither_rows=None):
    s = _surf(16, 16)
    s.fill(base)
    for y in range(16):
        for x in range(16):
            # checker patches, sparse
            if (x + y) % 2 == 0 and rng.random() < 0.22:
                s.set_at((x, y), alt)
    for col in specks:
        for _ in range(n_specks):
            s.set_at((rng.randrange(16), rng.randrange(16)), col)
    return s


def _checker_patch(s, rng, col, count):
    for _ in range(count):
        px, py = rng.randrange(14), rng.randrange(14)
        for dy in range(2):
            for dx in range(2):
                if (dx + dy) % 2 == 0:
                    _px(s, px + dx, py + dy, col)


def _edge(rng):
    s = _surf(16, 16)
    ramp = [P.LIGHT, P.LEAF, P.MID, P.DARK]
    for y in range(16):
        for x in range(16):
            g = (y + 0.5) / 16 * (len(ramp) - 1)
            i = int(g)
            if (g - i) * 16 > BAYER[y % 4][x % 4]:
                i += 1
            s.set_at((x, y), ramp[min(i, len(ramp) - 1)])
    return s


def build_ground():
    g = {}
    for k in range(3):
        rng = random.Random(100 + k)
        f = _tile(P.DEEP, P.DARK, rng, (P.INK,), 4)
        _checker_patch(f, rng, P.INK, 2)
        g["forest" if k == 0 else f"forest{k}"] = f
        rng = random.Random(200 + k)
        t = _tile(P.LIGHT, P.LEAF, rng, (P.SUN,), 5)
        _checker_patch(t, rng, P.SUN, 2)
        g["grass" if k == 0 else f"grass{k}"] = t
        rng = random.Random(300 + k)
        m = _tile(P.SUN, P.LIGHT, rng, (P.GLOW,), 5)
        _checker_patch(m, rng, P.GLOW, 1)
        for _ in range(2 + k % 2):
            fx, fy = rng.randrange(1, 15), rng.randrange(1, 15)
            m.set_at((fx, fy), P.FLOWER)
        g["meadow" if k == 0 else f"meadow{k}"] = m
    g["edge"] = _edge(random.Random(400))
    # edge variants: mirrored / flipped for variety
    g["edge1"] = pygame.transform.flip(g["edge"], True, False)
    g["edge2"] = _edge_shifted(g["edge"])
    return g


def _edge_shifted(e):
    s = _surf(16, 16)
    for y in range(16):
        for x in range(16):
            s.set_at((x, y), e.get_at(((x + 2) % 16, y)))
    return s


# ------------------------------------------------------------------ boy
W, H = 8, 14


def _rect(s, x, y, w, h, c):
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            _px(s, xx, yy, c)


def _boy_side(frame):
    """Facing right. frame 0 standing, 1..6 walk cycle."""
    s = _surf(W, H)
    if frame == 0:
        stride, bob, swing = 0, 0, 0
    else:
        ph = (frame - 1) / 6 * 2 * math.pi
        stride = round(2 * math.sin(ph))
        swing = round(math.sin(ph))
        bob = 1 if abs(stride) < 1 else 0
    top = -bob
    # legs: back leg and front leg, foot offset by stride
    for k, off in enumerate((stride, -stride)):
        col = P.PANTS if k else P.INK
        for y in range(9, 14):
            xx = 3 + round(off * (y - 8) / 5)
            _rect(s, xx, y - bob if False else y, 2, 1, col)
    _rect(s, 2, 8 + top, 4, 2, P.PANTS)
    # head: hair, skin face
    _rect(s, 3, top + 1, 4, 4, P.SKIN)
    _rect(s, 2, top, 5, 2, P.HAIR)
    _rect(s, 2, top + 2, 2, 2, P.HAIR)
    _px(s, 5, top + 3, P.INK)
    # torso
    _rect(s, 2, top + 5, 4, 4, P.SHIRT)
    _rect(s, 2, top + 8, 4, 1, P.SHIRT_DARK)
    # arm
    _rect(s, 3 + swing, top + 5, 2, 3, P.SHIRT_DARK)
    _px(s, 3 + swing, top + 8, P.SKIN)
    return s


def build_boy():
    out = {"left": [], "right": []}
    for f in range(7):
        r = _boy_side(f)
        out["right"].append(r)
        out["left"].append(pygame.transform.flip(r, True, False))
    return out
