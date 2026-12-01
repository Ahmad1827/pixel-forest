"""Render all sprites x4 to tools/sprite_sheet.png (run from repo root: python tools/sprite_sheet.py)."""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
os.environ.setdefault("SDL_VIDEODRIVER", "dummy")
import pygame

from forest import palette as P, sprites

S = 4
pygame.init()
pygame.display.set_mode((1, 1))
trees, ground, boy = sprites.build_trees(), sprites.build_ground(), sprites.build_boy()
sheet = pygame.Surface((1100, 760))
sheet.fill(P.GLOW)
x = 8
for t in trees:
    sheet.blit(pygame.transform.scale_by(t, S), (x, 8))
    x += t.get_width() * S + 12
y = 8 + 64 * S + 12
x = 8
for k in sorted(ground):
    sheet.blit(pygame.transform.scale_by(ground[k], S), (x, y))
    x += 16 * S + 6
    if x > 1000:
        x, y = 8, y + 16 * S + 6
y += 16 * S + 14
for d in ("down", "up", "left", "right"):
    x = 8
    for f in boy[d]:
        sheet.blit(pygame.transform.scale_by(f, S), (x, y))
        x += 10 * S + 10
    y += 16 * S + 6
pygame.image.save(sheet, os.path.join(os.path.dirname(os.path.abspath(__file__)), "sprite_sheet.png"))
print("ok")
