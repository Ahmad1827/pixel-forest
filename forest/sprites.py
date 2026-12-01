"""Procedural pixel sprites. Hard pixels only, colours from forest.palette."""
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
# sun is upper-left: left/top lit, right/bottom dark
_TREE_RAMP = [P.SUN, P.LEAF, P.MID, P.DARK, P.DEEP]


def _shade(v, x, y):
    """v in ~[0,1] (0 lit .. 1 dark) -> palette colour, checker dither at band borders."""
    n = len(_TREE_RAMP)
    f = min(max(v, 0.0), 0.999) * (n - 1)
    i = int(f)
    frac = f - i
    if frac > 0.62 and (x + y) % 2 == 0:
        i += 1
    elif frac > 0.38 and (x + y) % 2 == 0 and frac < 0.62:
        i += 1
    return _TREE_RAMP[min(i, n - 1)]


def _tree(w, h, tiers, trunk_h, seed):
    rng = random.Random(seed)
    s = _surf(w, h)
    cx = w // 2
    # trunk
    for y in range(h - trunk_h, h):
        for x in range(cx - 2, cx + 2):
            _px(s, x, y, P.TRUNK_LIT if x == cx - 2 else P.TRUNK)
    _px(s, cx - 1, h - 1, P.INK)
    _px(s, cx, h - 1, P.INK)
    fh = h - trunk_h + 3  # foliage height (tucks over trunk top)
    step = fh / (tiers + 1)
    for i in range(tiers):
        y0 = int(i * step)
        y1 = min(fh - 1, int(y0 + step * 2))
        hw = (w / 2 - 1) * (0.5 + 0.5 * (i + 1) / tiers)
        for y in range(y0, y1 + 1):
            t = (y - y0) / max(1, y1 - y0)
            half = max(0.6, hw * t)
            # ragged outline
            half += rng.choice((-1, 0, 0, 1)) * 0.7 if t > 0.3 else 0
            if y == y1:
                half -= 1.5
            lo, hi = int(round(cx - half)), int(round(cx + half))
            for x in range(lo, hi + 1):
                u = (x - cx) / max(1.0, half)  # -1 left .. 1 right
                v = 0.5 + 0.38 * u + 0.30 * (t - 0.4) + 0.1 * (i / tiers - 0.5)
                if x in (lo, hi) and u > 0.5:
                    v += 0.2
                if y == y1 - 1 or y == y1:
                    v += 0.25
                if rng.random() < 0.06:
                    v += 0.18 * rng.choice((-1, 1))
                _px(s, x, y, _shade(v - 0.05, x, y))
        # dark underside shadow row beneath tier
    # sunlit tip
    _px(s, cx, 0, P.SUN)
    return s


def build_trees():
    specs = [(28, 46, 3, 7, 1), (34, 58, 4, 8, 2), (26, 40, 3, 6, 3), (38, 64, 4, 9, 4)]
    return [_tree(*sp) for sp in specs]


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
W, H = 10, 16


def _rect(s, x, y, w, h, c):
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            _px(s, xx, yy, c)


def _boy_front(frame, back):
    s = _surf(W, H)
    bob = 1 if frame == 2 else 0
    # legs
    ll = 5 if frame == 1 else 4
    rl = 5 if frame == 3 else 4
    if bob:
        ll = rl = 6
    _rect(s, 3, 16 - ll, 2, ll, P.PANTS)
    _rect(s, 5, 16 - rl, 2, rl, P.PANTS)
    top = 0 - bob
    # head + hair
    _rect(s, 2, top + 1, 6, 5, P.SKIN)
    _rect(s, 2, top, 6, 2, P.HAIR)
    _px(s, 2, top + 2, P.HAIR)
    _px(s, 7, top + 2, P.HAIR)
    if back:
        _rect(s, 2, top, 6, 5, P.HAIR)
        _rect(s, 3, top + 5, 4, 1, P.SKIN)
    else:
        _px(s, 3, top + 3, P.INK)
        _px(s, 6, top + 3, P.INK)
    # torso + arms
    _rect(s, 2, top + 6, 6, 5, P.SHIRT)
    _rect(s, 2, top + 10, 6, 1, P.SHIRT_DARK)
    _rect(s, 6, top + 6, 2, 4, P.SHIRT_DARK)
    swing = {1: (0, 1), 3: (1, 0)}.get(frame, (0, 0))
    _rect(s, 1, top + 7 + swing[0], 1, 3, P.SHIRT)
    _rect(s, 8, top + 7 + swing[1], 1, 3, P.SHIRT_DARK)
    _px(s, 1, top + 10 + swing[0], P.SKIN)
    _px(s, 8, top + 10 + swing[1], P.SKIN)
    _rect(s, 3, 11 - bob - 0, 4, 1, P.PANTS)
    return s


def _boy_side(frame):
    """Facing right."""
    s = _surf(W, H)
    bob = 1 if frame in (1, 3) else 0
    top = -bob if frame == 2 else 0
    # legs: (back leg x, front leg x) strides
    stride = {0: (0, 0), 1: (-2, 1), 2: (0, 0), 3: (1, -2)}[frame]
    for off, c in ((stride[0], P.PANTS), (stride[1], P.PANTS)):
        for y in range(11, 16):
            xx = 4 + off * (y - 10) // 5 if off else 4
            _rect(s, xx, y, 2, 1, c)
    _rect(s, 3, 10 + top, 5, 1 + (-top), P.PANTS)
    # head
    _rect(s, 3, top + 1, 5, 5, P.SKIN)
    _rect(s, 2, top, 6, 2, P.HAIR)
    _rect(s, 2, top + 2, 3, 3, P.HAIR)
    _px(s, 6, top + 3, P.INK)
    # torso
    _rect(s, 3, top + 6, 5, 4, P.SHIRT)
    _rect(s, 3, top + 9, 5, 1, P.SHIRT_DARK)
    # arm swings
    ax = {0: 5, 1: 3, 2: 5, 3: 6}[frame]
    _rect(s, ax, top + 7, 2, 3, P.SHIRT_DARK)
    _px(s, ax, top + 10, P.SKIN)
    return s


def build_boy():
    out = {"down": [], "up": [], "right": [], "left": []}
    for f in range(4):
        out["down"].append(_boy_front(f, False))
        out["up"].append(_boy_front(f, True))
        r = _boy_side(f)
        out["right"].append(r)
        out["left"].append(pygame.transform.flip(r, True, False))
    return out
