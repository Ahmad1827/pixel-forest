"""Procedural pixel sprites. Hard pixels only, colours from forest.palette."""
import math

import pygame

from . import palette as P


def _surf(w, h):
    return pygame.Surface((w, h), pygame.SRCALPHA)


def _px(s, x, y, c):
    if 0 <= x < s.get_width() and 0 <= y < s.get_height():
        s.set_at((x, y), c)


def _hash01(*a):
    h = 0x9E3779B9
    for v in a:
        h = ((h ^ (int(v) & 0xFFFFFFFF)) * 0x85EBCA6B) & 0xFFFFFFFF
        h ^= h >> 13
    h = (h * 0xC2B2AE35) & 0xFFFFFFFF
    h ^= h >> 16
    return h / 4294967296.0


# ---------------------------------------------------------------- trees
# Flat silhouette pines like the painting: a tall narrow spire with a
# sawtooth outline of drooping tiers, chevron needle dashes one shade
# lighter, the right side in shadow. Backlit trees get a bright rim.

def _vnoise(seed, x, y):
    """Smooth value noise in 0..1 (pure Python, sprite build time only)."""
    xi, yi = math.floor(x), math.floor(y)
    fx, fy = x - xi, y - yi
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a, b = _hash01(seed, xi, yi), _hash01(seed, xi + 1, yi)
    c, d = _hash01(seed, xi, yi + 1), _hash01(seed, xi + 1, yi + 1)
    return (a + (b - a) * fx) * (1 - fy) + (c + (d - c) * fx) * fy


def _pine(w, h, tone, seed, rim=None, hl=None):
    """A hand-painted-looking pine: irregular branch tiers (uneven spacing, each side
    its own length), a slight lean, bulging foliage clumps, dark gaps under each
    tier, chevron brush strokes and small light clusters, lit from the upper left."""
    shades = tone                        # 4 colours, lightest first
    s = _surf(w, h)
    rnd = lambda *a: _hash01(seed, *a)
    top = 3
    # irregular tiers: (start row, length, left reach, right reach, centre wobble)
    tiers, y = [], top
    while y < h:
        ln = 5.5 + rnd(y, 1) * 5.5
        tiers.append((y, ln, 0.72 + rnd(y, 2) * 0.45, 0.72 + rnd(y, 3) * 0.45, (rnd(y, 4) - 0.5) * 1.6))
        y += ln
    lean = (rnd(9) - 0.5) * 5.0
    ti = 0
    for y in range(h):
        r = max(0.0, (y - top) / (h - top))
        cx = (w - 1) / 2.0 + lean * (1.0 - r) ** 2
        if y < top:                       # crooked leader
            _px(s, int(round(cx + (y == 0) * (rnd(5) > 0.5))), y, shades[1])
            continue
        while ti + 1 < len(tiers) and y >= tiers[ti + 1][0]:
            ti += 1
        y0, ln, kl, kr, wob = tiers[ti]
        ph = min(1.0, (y - y0) / ln)
        cxt = cx + wob * ph
        env = (w / 2.0 - 0.5) * r ** 0.88
        prof = 0.4 + 0.6 * ph ** 1.4                       # deep notch between tiers
        bulge = (_vnoise(seed, y / 3.0, 7.0) - 0.5) * 2.6  # lumpy outline
        hl_ = env * prof * kl + bulge + (rnd(y, 5) - 0.5) * 1.2
        hr_ = env * prof * kr - bulge * 0.6 + (rnd(y, 6) - 0.5) * 1.2
        lo, hi = int(round(cxt - hl_)), int(round(cxt + hr_))
        # spiky twigs at the hem of each tier, uneven per side
        if ph > 0.65:
            for side, edge, k_ in ((-1, lo, kl), (1, hi, kr)):
                n_sp = int((ph - 0.65) / 0.35 * 4.0 * k_ * min(1.0, env / 6.0))
                for k in range(1, n_sp + 1):
                    if rnd(y, side, k) < 0.7:
                        col = rim if (rim and side < 0) else (shades[1] if side < 0 else shades[3])
                        _px(s, edge + side * k, y + (k > 2), col)
        for x in range(lo, hi + 1):
            if y > h - 1 - int(5 * rnd(x // 2, 11)):
                continue                                   # ragged hanging skirt
            dx = x - cxt
            a = dx / max(1.0, hl_ if dx < 0 else hr_)
            # chevron brush strokes following each branch down and outward
            band = ((y - y0 - abs(dx) * (0.45 + 0.2 * rnd(ti, 8))) / ln) % 1.0
            v = 0.16 + 0.36 * a + 0.62 * band ** 1.4 + 0.1 * r
            v += (_vnoise(seed, x / 3.0, y / 1.1) - 0.5) * 0.45            # clumpy strokes
            v += (_vnoise(seed + 7, x / 1.6, y / 1.6) - 0.5) * 0.22         # fine needle detail
            if ph > 0.82 and abs(a) < 0.75 and rnd(x, y, 12) < 0.55:
                v += 0.35                                                    # dark gap under the tier
            k = min(3, max(0, int(v * 3.0)))
            col = shades[k]
            # small light clusters on the sunny upper-left of each tier
            if a < 0.1 and band < 0.3 and _vnoise(seed + 3, x / 2.0, y / 2.0) > 0.68:
                col = shades[0]
                if hl and band < 0.15:
                    col = hl
            if rim and x <= lo + 1 + (band < 0.35) and band < 0.6:
                col = rim
            elif rim and x >= hi and band < 0.25:
                col = rim
            _px(s, x, y, col)
    return s


TREE_SPECS = [(25, 56, 1), (29, 66, 2), (33, 76, 3), (39, 88, 4), (43, 100, 5), (49, 112, 6)]
NUM_TONES = len(P.TONES)
SHAPES = 3


def build_trees():
    """trees[(size, shape, tone, rim)] -> Surface. Each size has SHAPES different trees
    so neighbours never look stamped. rim: 0 none, 1 backlit (dark body, bright rim)."""
    out = {}
    for v, (w, h, sd) in enumerate(TREE_SPECS):
        for sh in range(SHAPES):
            seed = sd + sh * 101
            for t in range(1, NUM_TONES):
                out[(v, sh, t, 0)] = _pine(w, h, P.TONES[t], seed, hl=P.Y2 if t == NUM_TONES - 1 else None)
            out[(v, sh, 1, 1)] = _pine(w, h, P.TONES[0], seed + 50, rim=P.Y1)
            out[(v, sh, 2, 1)] = _pine(w, h, P.TONES[1], seed + 60, rim=P.Y1)
    return out


def tree_shadow(w, h):
    """Shadow polygon (relative to the trunk base) cast toward the lower right."""
    b = w * 0.3
    return [(-b, -1), (b, -1), (h * 0.5, h * 0.22)]


def build_foreground():
    specs = [(61, 130, 11), (67, 146, 12), (73, 162, 13), (63, 138, 14)]
    return [_pine(w, h, P.FG_TONE, sd) for (w, h, sd) in specs]


# ------------------------------------------------------------------ boy
# All frames share one 17x14 canvas anchored at the feet (x=8, bottom row), so
# switching poses never shifts him. Facing right; left is a mirror around x=8.
BOY_W, BOY_H = 17, 17
ANCHOR = (8, 16)          # feet: bottom-centre of every frame
_OLD_DY = 3               # resting poses are drawn on a 17x14 grid and dropped into the 17x17 frame


def _rect(s, x, y, w, h, c):
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            _px(s, xx, yy, c)


def _line(s, a, b, col):
    n = max(abs(b[0] - a[0]), abs(b[1] - a[1]), 1)
    for i in range(n + 1):
        _px(s, round(a[0] + (b[0] - a[0]) * i / n), round(a[1] + (b[1] - a[1]) * i / n), col)


def _head(s, x, y):
    """3x3 head, top-left at (x, y), facing right: black hair over the back and top."""
    _rect(s, x, y, 3, 3, P.SKIN)
    _rect(s, x, y, 3, 1, P.HAIR)
    _rect(s, x, y + 1, 1, 2, P.HAIR)
    _px(s, x + 3, y, P.HAIR)      # a tuft of fringe


def _figure(dy=0, near=(0, 0, 0, 0), far=(0, -1, 0, 0), near_hand=(0, 3), far_hand=(0, 3), breathe=0):
    """Articulated side-view figure facing right, feet on row 16.
    Legs: (knee dx, ankle dx, foot lift, extra knee raise); hands: (dx, dy) from the shoulder.
    dy shifts the upper body (positive = lower, for weight and crouches)."""
    s = _surf(BOY_W, BOY_H)
    cx = 8
    hip = (cx, 11 + dy)
    shoulder = (cx, 6 + dy)

    def leg(spec, col):
        kdx, adx, lift, kup = spec
        ankle = (cx + adx, 15 - lift)
        knee = (cx + kdx, (hip[1] + ankle[1]) // 2 - kup)
        _line(s, hip, knee, col)
        _line(s, knee, ankle, col)
        _px(s, ankle[0], ankle[1] + 1, P.SHOE)
        _px(s, ankle[0] + 1, ankle[1] + 1, P.SHOE)

    def arm(hand, col):
        end = (shoulder[0] + hand[0], shoulder[1] + hand[1] - breathe)
        _line(s, shoulder, end, col)
        _px(s, end[0], end[1], P.SKIN)

    arm(far_hand, P.SHIRT_DARK)                   # far side first, half hidden by the body
    leg(far, P.PANTS_DARK)
    _rect(s, cx - 1, 5 + dy, 3, 5, P.SHIRT)
    _rect(s, cx - 1, 10 + dy, 3, 1, P.SHIRT_DARK)
    _rect(s, cx - 1, 11 + dy, 3, 1, P.PANTS)
    _head(s, cx - 1, 2 + dy)
    leg(near, P.PANTS)
    arm(near_hand, P.SHIRT_DARK)
    return s


# one leg through a step: (knee dx, ankle dx, lift, knee raise)
_STEP = [(1, 2, 0, 0),    # heel strike, leg reaching forward
         (1, 1, 0, 0),    # loading: weight comes onto it
         (0, 0, 0, 0),    # mid-stance: straight under the body
         (0, -1, 0, 0),   # pushing back
         (-1, -2, 0, 0),  # toe-off, leg trailing
         (0, -1, 1, 0),   # foot leaves the ground, knee bends
         (1, 0, 2, 1),    # passing: knee forward, foot tucked up
         (1, 2, 1, 0)]    # swinging through to reach again


def _walk_frames():
    out = []
    for i in range(8):
        near, far = _STEP[i], _STEP[(i + 4) % 8]
        dip = 1 if i in (1, 5) else 0              # body sinks a pixel as weight lands
        hand_n = (max(-2, min(2, -near[1])), 3)    # arms counter-swing against the legs
        hand_f = (max(-2, min(2, -far[1])), 3)
        out.append(_figure(dy=dip, near=near, far=far, near_hand=hand_n, far_hand=hand_f))
    return out


def _stand(breathe=0):
    return _figure(near=(0, 0, 0, 0), far=(0, -1, 0, 0), near_hand=(0, 3), far_hand=(-1, 3), breathe=breathe)


def _jump_frames():
    return {
        # anticipation: knees bend, arms swing back
        "jump_crouch": _figure(dy=2, near=(2, 0, 0, 0), far=(1, -1, 0, 0), near_hand=(-2, 2), far_hand=(-3, 2)),
        # take-off / rising: body stretched, arms thrown up, back leg trailing
        "jump_rise": _figure(dy=-1, near=(0, 1, 1, 0), far=(-1, -2, 2, 0), near_hand=(1, -4), far_hand=(-1, -3)),
        # top of the arc and falling: knees tucked, arms out for balance
        "jump_fall": _figure(dy=0, near=(2, 1, 2, 1), far=(1, -1, 2, 1), near_hand=(2, -1), far_hand=(-2, -1)),
        # landing squash: knees absorb it, arms forward
        "jump_land": _figure(dy=2, near=(2, 1, 0, 0), far=(1, -1, 0, 0), near_hand=(2, 2), far_hand=(1, 2)),
    }


def _drop(old):
    s = _surf(BOY_W, BOY_H)
    s.blit(old, (0, _OLD_DY))
    return s


def _crouch():
    s = _surf(BOY_W, 14)
    _head(s, 8, 4)
    _rect(s, 8, 7, 3, 4, P.SHIRT)
    _rect(s, 8, 10, 3, 1, P.SHIRT_DARK)
    _rect(s, 9, 11, 3, 1, P.PANTS)                       # thighs forward
    _rect(s, 11, 12, 1, 1, P.PANTS)
    _px(s, 8, 11, P.PANTS_DARK)
    _px(s, 8, 12, P.PANTS_DARK)
    _rect(s, 8, 13, 2, 1, P.SHOE)
    _rect(s, 11, 13, 2, 1, P.SHOE)
    _px(s, 10, 9, P.SKIN)                                # hand on knee
    return s


def _sit():
    s = _surf(BOY_W, 14)
    _head(s, 6, 6)
    _rect(s, 6, 9, 3, 4, P.SHIRT)
    _rect(s, 6, 12, 3, 1, P.SHIRT_DARK)
    _rect(s, 9, 12, 5, 1, P.PANTS)                       # legs stretched out on the grass
    _rect(s, 9, 13, 5, 1, P.PANTS_DARK)
    _px(s, 14, 12, P.SHOE)
    _px(s, 14, 13, P.SHOE)
    _px(s, 5, 10, P.SHIRT_DARK)                          # arm propped behind
    _px(s, 5, 11, P.SHIRT_DARK)
    _px(s, 5, 12, P.SKIN)
    return s


def _recline():
    s = _surf(BOY_W, 14)
    _head(s, 3, 9)
    _rect(s, 5, 10, 2, 3, P.SHIRT)
    _rect(s, 7, 11, 2, 2, P.SHIRT)
    _rect(s, 5, 12, 4, 1, P.SHIRT_DARK)
    _rect(s, 9, 12, 5, 1, P.PANTS)
    _rect(s, 9, 13, 5, 1, P.PANTS_DARK)
    _px(s, 14, 12, P.SHOE)
    _px(s, 14, 13, P.SHOE)
    _px(s, 4, 13, P.SHIRT_DARK)                          # elbow in the grass
    return s


def _lie(breathe=0):
    """Lying in the grass like the painting: head on the left, feet to the right."""
    s = _surf(BOY_W, 14)
    y = 9
    _rect(s, 0, y + 1, 2, 2, P.HAIR)
    _px(s, 1, y, P.HAIR)
    _rect(s, 2, y + 1, 1, 2, P.SKIN)
    _rect(s, 3, y + 1 - breathe, 5, 3 + breathe, P.SHIRT)
    _rect(s, 3, y + 3, 5, 1, P.SHIRT_DARK)
    _px(s, 5, y + 1 - breathe, P.SKIN)                   # hand resting on his chest
    _rect(s, 8, y + 2, 4, 2, P.PANTS)
    _rect(s, 12, y + 3, 2, 2, P.PANTS)
    _rect(s, 9, y + 3, 3, 1, P.PANTS_DARK)
    _px(s, 14, y + 3, P.SHOE)
    _px(s, 14, y + 4, P.SHOE)
    return s


def build_boy():
    """frames[dir][pose] -> list of Surfaces (17x17, feet at ANCHOR)."""
    right = {
        "walk": _walk_frames(),
        "stand": [_stand(), _stand(breathe=1)],
        "crouch": [_drop(_crouch())],
        "sit": [_drop(_sit())],
        "recline": [_drop(_recline())],
        "lie": [_drop(_lie()), _drop(_lie(breathe=1))],
    }
    right.update({k: [v] for k, v in _jump_frames().items()})
    left = {k: [pygame.transform.flip(f, True, False) for f in v] for k, v in right.items()}
    return {"right": right, "left": left}


# --------------------------------------------------------------- grass tufts
def _tuft(cols, bend, seed):
    """A small clump of 3 grass blades (5x6). bend -1/0/1 tilts the blade tips."""
    s = _surf(7, 6)
    for i, (bx, hgt) in enumerate(((1, 4 + (seed % 2)), (3, 5 + (seed % 3 == 0)), (5, 3 + (seed % 2)))):
        for k in range(hgt):
            lean = bend if k >= hgt - 2 else 0
            if k == hgt - 1 and bend:
                lean = bend * 2 if hgt > 4 else bend
            col = cols[0] if k >= hgt - 2 else cols[1]
            _px(s, bx + lean, 5 - k, col)
    return s


def build_tufts():
    """tufts[(tone, bend, variant)]; tone 0 sunlit, 1 shade."""
    tones = [(P.Y1, P.M2), (P.M2, P.M1)]
    return {(t, b, v): _tuft(tones[t], b, v) for t in range(2) for b in (-1, 0, 1) for v in range(3)}
