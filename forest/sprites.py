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


def _pine(w, h, tiers, trunk_h, seed, ramp, lit):
    """Narrow spiky pine: sawtooth tiers with drooping branch tips.
    ramp: 3 colours light->dark for the body; lit: (rim, speckle...) colours or None."""
    rng = random.Random(seed)
    s = _surf(w, h)
    cx = w // 2
    fh = h - trunk_h
    if trunk_h:
        for y in range(fh - 3, h):
            _px(s, cx - 1, y, ramp[-2])
            _px(s, cx, y, ramp[-1])
    step = (fh - 4) / (tiers + 0.7)
    droop = max(2, int(step * 0.55))
    for i in range(tiers):
        y0 = int(3 + i * step)
        y1 = int(y0 + step * 1.7)
        if i == tiers - 1:
            y1 = fh - droop - 1
        hw = (w / 2 - 0.5) * (0.28 + 0.72 * (i + 1) / tiers)
        rows = {}
        for y in range(y0, y1 + droop + 1):
            t = min(1.0, (y - y0) / max(1, y1 - y0))
            half = hw * ((0.3 if i else 0.0) + (0.7 if i else 1.0) * t)
            half += (1.5 if y % 2 == 0 else 0.0) * t + rng.choice((0, 0, 1)) * t
            if y > y1:  # drooping branch tips: only the outer edge continues down
                k = (y - y1) / droop
                inner = hw * (1 - 0.55 * k)
                rows[y] = (inner, hw + 1.5)
            else:
                rows[y] = (0.0, half)
        for y, (inner, half) in rows.items():
            lo, hi = int(round(cx - half)), int(round(cx + half))
            for x in range(lo, hi + 1):
                if abs(x - cx) < inner and y > y1:
                    continue
                u = (x - cx) / max(1.0, half)
                t = (y - y0) / max(1.0, (y1 + droop - y0))
                v = 0.72 + 0.25 * u + 0.35 * (t - 0.3)
                if y >= y1 + droop - 1 or (y > y1 and abs(x - cx) >= inner):
                    v += 0.25
                if rng.random() < 0.06:
                    v += 0.2 * rng.choice((-1, 1))
                col = _pick(ramp, v, x, y)
                if lit and x <= lo + 1 and y < y1 + 1:
                    if rng.random() < 0.7:
                        col = lit[0]
                    elif rng.random() < 0.5:
                        col = lit[1]
                _px(s, x, y, col)
            if lit and y == y0 + 1 and i:
                _px(s, lo - 1, y + 1, lit[1])
    # pointed top
    for k in range(4):
        _px(s, cx, k, ramp[min(k // 2, len(ramp) - 1)])
    if lit:
        _px(s, cx - 1, 3, lit[0])
        _px(s, cx, 0, lit[1])
    return s


def build_trees():
    ramp = [P.LEAF, P.MID, P.DARK]
    lit = [P.LEAF, P.LIGHT]
    specs = [(24, 48, 6, 2, 1), (28, 58, 7, 2, 2), (34, 68, 8, 2, 3), (40, 80, 9, 2, 4)]
    return [_pine(w, h, n, tr, sd, ramp, lit) for (w, h, n, tr, sd) in specs]


def build_foreground():
    ramp = [P.DEEP, P.DEEP, P.INK]
    specs = [(40, 76, 7, 0, 11), (52, 100, 9, 0, 12), (62, 120, 10, 0, 13)]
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
