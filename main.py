"""Pixel Forest — walk forever through a sunlit pixel pine forest.

WASD / arrows to walk. F11 fullscreen. F12 screenshot. Esc quits.
"""
import os
import sys
import time
import random
import pygame

from forest.lighting import Lighting, W, H
from forest.world import World, Camera
from forest import sprites
from forest import palette as P

SPEED = 42.0          # px / s at internal resolution
ANIM_FPS = 8.0
TILE = 16


DEMO = os.environ.get("PF_DEMO") == "1"


class DemoKeys:
    """Fake key state for the automated screenshot run (PF_DEMO=1)."""
    def __init__(self, t):
        phase = int(t / 3) % 4
        self.down = {0: {pygame.K_d}, 1: {pygame.K_s, pygame.K_d}, 2: {pygame.K_w}, 3: {pygame.K_a, pygame.K_s}}[phase]

    def __getitem__(self, k):
        return k in self.down


class Player:
    def __init__(self, x, y):
        self.x, self.y = x, y
        self.dir = "down"
        self.anim = 0.0
        self.moving = False

    def update(self, dt, keys, world):
        dx = (keys[pygame.K_d] or keys[pygame.K_RIGHT]) - (keys[pygame.K_a] or keys[pygame.K_LEFT])
        dy = (keys[pygame.K_s] or keys[pygame.K_DOWN]) - (keys[pygame.K_w] or keys[pygame.K_UP])
        self.moving = bool(dx or dy)
        if not self.moving:
            self.anim = 0.0
            return
        if dx and dy:
            dx *= 0.7071; dy *= 0.7071
        if abs(dx) > abs(dy):
            self.dir = "right" if dx > 0 else "left"
        else:
            self.dir = "down" if dy > 0 else "up"
        nx = self.x + dx * SPEED * dt
        ny = self.y + dy * SPEED * dt
        # slide along trunks
        if not world.blocked(nx, self.y):
            self.x = nx
        if not world.blocked(self.x, ny):
            self.y = ny
        self.anim += dt * ANIM_FPS


def find_start(world):
    """Spawn on the edge of a clearing near the origin."""
    best = (0, 0)
    for r in range(0, 4000, 32):
        for i in range(16):
            import math
            a = i / 16 * math.tau
            x, y = math.cos(a) * r, math.sin(a) * r
            if world.clearing(x, y) > 0.7 and not world.blocked(x, y):
                return x, y
    return best


def main():
    os.environ.setdefault("SDL_HINT_RENDER_SCALE_QUALITY", "0")
    pygame.init()
    pygame.display.set_caption("Pixel Forest")
    info = pygame.display.Info()
    scale = max(1, min((info.current_w - 80) // W, (info.current_h - 120) // H))
    window = pygame.display.set_mode((W * scale, H * scale), pygame.RESIZABLE)
    canvas = pygame.Surface((W, H), 0, 32)

    trees = sprites.build_trees()
    ground = sprites.build_ground()
    boy = sprites.build_boy()
    ground_keys = {k: [ground[g] for g in sorted(ground) if g.rstrip("0123456789") == k] for k in
                   {g.rstrip("0123456789") for g in ground}}

    seed = int(sys.argv[1]) if len(sys.argv) > 1 else random.randrange(1 << 30)
    world = World(seed)
    px, py = find_start(world)
    player = Player(px, py)
    cam = Camera(px - W / 2, py - H / 2)
    cam.snap(px, py)
    light = Lighting()
    ground_layers = [pygame.Surface((W, H), 0, 32) for _ in range(3)]

    clock = pygame.time.Clock()
    t = 0.0
    fullscreen = False
    while True:
        dt = min(clock.tick(60) / 1000.0, 0.05)
        t += dt
        for e in pygame.event.get():
            if e.type == pygame.QUIT or (e.type == pygame.KEYDOWN and e.key == pygame.K_ESCAPE):
                pygame.quit(); return
            if e.type == pygame.KEYDOWN and e.key == pygame.K_F11:
                fullscreen = not fullscreen
                window = pygame.display.set_mode((0, 0), pygame.FULLSCREEN) if fullscreen else \
                    pygame.display.set_mode((W * scale, H * scale), pygame.RESIZABLE)
            if e.type == pygame.KEYDOWN and e.key == pygame.K_F12:
                os.makedirs("shots", exist_ok=True)
                pygame.image.save(canvas, f"shots/shot_{int(time.time())}.png")

        keys = pygame.key.get_pressed()
        if DEMO:
            keys = DemoKeys(t)
        player.update(dt, keys, world)
        cam.follow(player.x, player.y, dt)
        world.update(cam.x, cam.y)
        cx, cy = int(round(cam.x)), int(round(cam.y))

        # ground: three full tile layers, mixed per pixel by the clearing field
        tx0, ty0 = cx // TILE, cy // TILE
        for name, layer in zip(("forest", "grass", "meadow"), ground_layers):
            var = ground_keys[name]
            for ty in range(ty0, ty0 + H // TILE + 2):
                for tx in range(tx0, tx0 + W // TILE + 2):
                    img = var[((tx * 73856093) ^ (ty * 19349663)) % len(var)]
                    layer.blit(img, (tx * TILE - cx, ty * TILE - cy))
        light.ground_mix(ground_layers, world, cx, cy, canvas)

        # depth-sorted sprites (trees in front hide the boy)
        margin = 64
        rect = pygame.Rect(cx - margin, cy - margin, W + margin * 2, H + margin * 2)
        draw = []
        for (x, y, v) in world.trees_in(rect):
            img = trees[v % len(trees)]
            draw.append((y, img, x - img.get_width() // 2, y - img.get_height()))
        frames = boy[player.dir]
        fi = 0 if not player.moving else 1 + int(player.anim) % (len(frames) - 1)
        bimg = frames[fi]
        draw.append((player.y, bimg, int(round(player.x)) - bimg.get_width() // 2, int(round(player.y)) - bimg.get_height()))
        draw.sort(key=lambda d: d[0])
        for _, img, x, y in draw:
            canvas.blit(img, (x - cx, y - cy))

        light.apply(canvas, world, cx, cy, t)

        # hard-pixel integer upscale, letterboxed
        ww, wh = window.get_size()
        s = max(1, min(ww // W, wh // H))
        scaled = pygame.transform.scale(canvas, (W * s, H * s))
        window.fill(P.INK)
        window.blit(scaled, ((ww - W * s) // 2, (wh - H * s) // 2))
        pygame.display.flip()
        if DEMO:
            for st in (1.0, 4.0, 8.0, 12.0):
                if t - dt < st <= t:
                    os.makedirs("shots", exist_ok=True)
                    pygame.image.save(canvas, f"shots/demo_{int(st)}.png")
            if t > 12.5:
                pygame.quit(); return


if __name__ == "__main__":
    main()
