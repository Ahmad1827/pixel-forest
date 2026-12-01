"""Render all sprites x4 to tools/sprite_sheet.png (run from repo root: python tools/sprite_sheet.py)."""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
import pygame

from forest import palette as P, sprites

S = 3
pygame.init()
pygame.display.set_mode((1, 1))
trees, boy, fg = sprites.build_trees(), sprites.build_boy(), sprites.build_foreground()
sheet = pygame.Surface((1400, 1200))
sheet.fill(P.BG)
y = 6
for row in [[k for k in sorted(trees) if k[0] == v and k[1] == sh] for v, sh in ((2, 0), (5, 1))]:
    x = 6
    for k in row:
        sheet.blit(pygame.transform.scale_by(trees[k], S), (x, y))
        x += trees[k].get_width() * S + 6
    y += 94 * S + 8
x = 6
for d in ("left", "right"):
    for f in boy[d]:
        sheet.blit(pygame.transform.scale_by(f, 5), (x, y))
        x += f.get_width() * 5 + 8
for k in ("lie_right", "lie_left"):
    sheet.blit(pygame.transform.scale_by(boy[k], 5), (x, y + 30))
    x += 16 * 5 + 10
y += 80
sheet.fill(P.M1, (0, y, 1400, 1200 - y))
x = 6
for f in fg:
    sheet.blit(pygame.transform.scale_by(f, 2), (x, y + 6))
    x += f.get_width() * 2 + 10
pygame.image.save(sheet, os.path.join(os.path.dirname(os.path.abspath(__file__)), "sprite_sheet.png"))
print("ok")
