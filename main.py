"""Pixel Forest — walk forever through a sunlit pixel pine forest.

A/D or left/right arrows to walk, Space / W / Up to jump.
Stand still and he sits, then lies down in the grass.
F11 fullscreen. F12 screenshot. Esc quits.
"""
import math
import os
import sys
import time
import random
import pygame

from forest.lighting import Lighting, W as CW, H as CH
from forest.world import World, Camera, VIEW_W as W, VIEW_H as H
from forest.player import Player
from forest import fx as FX
from forest import sprites
from forest import palette as P

DEMO = os.environ.get("PF_DEMO") == "1"


def demo_dx(t):
    """Scripted input for the automated screenshot run (PF_DEMO=1)."""
    return {0: 0, 1: 1, 2: 0, 3: -1}[int(t / 3) % 4]


DEMO_JUMPS = (4.5, 10.5)


def main():
    os.environ.setdefault("SDL_HINT_RENDER_SCALE_QUALITY", "0")
    os.environ.setdefault("SDL_VIDEO_CENTERED", "1")
    pygame.init()
    pygame.display.set_caption("Pixel Forest")
    info = pygame.display.Info()
    # Windows display scaling (125-150%) enlarges the window further, so stay well under the screen size;
    # the window is resizable (maximize or F11 for bigger, still pixel-perfect)
    scale = max(1, min(int(info.current_w * 0.55) // W, int(info.current_h * 0.55) // H))
    scale = int(os.environ.get("PF_SCALE", scale))
    window = pygame.display.set_mode((W * scale, H * scale), pygame.RESIZABLE)
    back = pygame.Surface((CW, CH), 0, 32)                          # ground + trees behind the walker
    front = pygame.Surface((CW, CH), pygame.SRCALPHA, 32)           # trees in front of him
    scaled_cache = {}

    trees = sprites.build_trees()
    tree_shadows = [sprites.tree_shadow(*trees[(v, 0, 1, 0)].get_size()) for v in range(len(sprites.TREE_SPECS))]
    boy = sprites.build_boy()
    fg = sprites.build_foreground()
    shadow = FX.build_shadows()

    seed = int(sys.argv[1]) if len(sys.argv) > 1 else random.randrange(1 << 30)
    world = World(seed)
    player = Player(0.0, world)
    cam = Camera(0.0, 0.0)
    cam.snap(player.x, player.y)
    light = Lighting(tree_shadows)
    flecks, motes, tufts = FX.Flecks(), FX.Motes(), FX.Tufts(sprites.build_tufts())

    clock = pygame.time.Clock()
    t = 0.0
    dt = 1 / 60
    fullscreen = False
    while True:
        # smoothed frame time: raw tick times jitter, which would make motion uneven
        raw = min(clock.tick(60) / 1000.0, 0.05)
        dt = raw if t == 0.0 else dt + (raw - dt) * 0.1
        t += dt
        jump = False
        for e in pygame.event.get():
            if e.type == pygame.KEYDOWN and e.key in (pygame.K_SPACE, pygame.K_w, pygame.K_UP):
                jump = True
            if e.type == pygame.QUIT or (e.type == pygame.KEYDOWN and e.key == pygame.K_ESCAPE):
                pygame.quit(); return
            if e.type == pygame.KEYDOWN and e.key == pygame.K_F11:
                fullscreen = not fullscreen
                window = pygame.display.set_mode((0, 0), pygame.FULLSCREEN) if fullscreen else \
                    pygame.display.set_mode((W * scale, H * scale), pygame.RESIZABLE)
            if e.type == pygame.KEYDOWN and e.key == pygame.K_F12:
                os.makedirs("shots", exist_ok=True)
                pygame.image.save(window, f"shots/shot_{int(time.time())}.png")

        if DEMO:
            dx = demo_dx(t)
            jump = any(t - dt < j <= t for j in DEMO_JUMPS)
        else:
            k = pygame.key.get_pressed()
            dx = (k[pygame.K_d] or k[pygame.K_RIGHT]) - (k[pygame.K_a] or k[pygame.K_LEFT])
        player.update(dt, dx, world, jump)
        for (x, y, d) in player.steps:
            flecks.kick(x, y, d, world.sun(x, y) > 0.35)
        for (kind, x, y, v) in player.events:
            lit = world.sun(x, y) > 0.35
            if kind == "takeoff":
                flecks.burst(x, y, lit, n=5, power=0.7)
            else:
                flecks.burst(x, y, lit, n=10, power=0.6 + min(v, 160.0) / 160.0)
        flecks.update(dt)

        # The camera eases after him. The world is drawn on its pixel grid and shifted by the
        # camera's fractional offset at screen resolution; the walker, grass, flecks and motes
        # are placed at exact screen positions. Nothing ever snaps in whole game pixels.
        cam.follow(player.x, player.y, dt)
        world.update(cam.x, cam.y)
        cx, cy = math.floor(cam.x), math.floor(cam.y)

        light.draw_ground(back, world, cx, cy)
        front.fill((0, 0, 0, 0))
        rect = pygame.Rect(cx - 24, cy - 8, CW + 48, CH + 110)
        for (x, y, v, tone, rim) in world.trees_in(rect):           # sorted back to front
            img = trees[(v, (x * 31 + y * 17) % sprites.SHAPES, tone, rim)]
            (front if y > player.y else back).blit(img, (x - img.get_width() // 2 - cx, y - img.get_height() + 2 - cy))
        light.apply(back, world, cx, cy, t)

        ww, wh = window.get_size()
        s = max(1, min(ww // W, wh // H))
        ox, oy = (ww - W * s) // 2, (wh - H * s) // 2
        if scaled_cache.get("s") != s:
            scaled_cache.clear()
            scaled_cache["s"] = s

        def big(img):
            r = scaled_cache.get(id(img))
            if r is None:
                r = scaled_cache[id(img)] = pygame.transform.scale(img, (img.get_width() * s, img.get_height() * s))
            return r

        def to_screen(wx, wy):
            return ox + round((wx - cam.x) * s), oy + round((wy - cam.y) * s)

        window.fill(P.INK)
        window.set_clip(pygame.Rect(ox, oy, W * s, H * s))
        shift = to_screen(cx, cy)
        window.blit(pygame.transform.scale(back, (CW * s, CH * s)), shift)

        vis_tufts = tufts.visible(world, cam.x, W)
        tufts.draw(window, vis_tufts, player, t, to_screen, big, front=False)
        # soft contact shadow: longer when he lies down, smaller and fainter the higher he jumps
        sh = big(shadow["lie" if player.lying_down else "stand"])
        if player.z > 0.5:
            k = max(0.45, 1.0 - player.z / 30.0)
            sh = pygame.transform.scale(sh, (max(2, int(sh.get_width() * k)), max(2, int(sh.get_height() * k))))
            sh.set_alpha(int(255 * (0.55 + 0.45 * k)))
        sx, sy = to_screen(player.x + (1.5 if player.lying_down else 0.5), player.y + 0.5)
        window.blit(sh, (sx - sh.get_width() // 2, sy - sh.get_height() // 2))
        bimg = big(player.frame(boy))
        bx, by = to_screen(player.x - sprites.ANCHOR[0], player.y - player.z - sprites.ANCHOR[1])
        window.blit(bimg, (bx, by))
        tufts.draw(window, vis_tufts, player, t, to_screen, big, front=True)
        flecks.draw(window, to_screen, s)
        window.blit(pygame.transform.scale(front, (CW * s, CH * s)), shift)
        motes.draw(window, world, cam.x, cam.y, t, to_screen, s)

        # near-black foreground pines, closer to the viewer => faster parallax
        fx0 = cam.x * 1.35
        for (x, v) in world.foreground_in(fx0 - 80, fx0 + W + 80):
            img = big(fg[v % len(fg)])
            top = 92 + (x * 7919) % 44
            window.blit(img, (ox + round((x - fx0) * s) - img.get_width() // 2, oy + top * s))
        window.set_clip(None)
        pygame.display.flip()
        if DEMO:
            for st in (1.0, 4.0, 4.58, 4.7, 4.85, 5.05, 5.2, 8.0, 12.0):
                if t - dt < st <= t:
                    os.makedirs("shots", exist_ok=True)
                    pygame.image.save(window, f"shots/demo_{st}.png")
            if t > 12.5:
                pygame.quit(); return


if __name__ == "__main__":
    main()
