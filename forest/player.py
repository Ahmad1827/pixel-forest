"""The walker: momentum, slope-aware speed, a physical jump and a small animation state machine.

He only moves left/right; his feet follow the meadow path. Standing still for a
moment, he sits down, leans back and lies in the grass; pressing a key makes him
get up again (the same frames in reverse) before he walks off.
"""
import math

SPEED = 34.0          # top walking speed, world px / s
ACCEL = 110.0         # px / s^2 when starting to walk
DECEL = 150.0         # px / s^2 when stopping
STRIDE_PX = 3.2       # world px travelled per walk frame (8 frames per cycle)
SETTLE_AFTER = 1.6    # seconds standing before he sits down
POSE_TIME = 0.13      # seconds per frame of the sit/stand transition
FOOT_Y = -4           # feet sit this far above the meadow's centre line
JUMP_V = 118.0        # take-off speed, px / s (about 18 px high)
GRAVITY = 380.0       # px / s^2
ANTICIPATION = 0.075  # crouch before take-off, s
LAND_TIME = 0.12      # squash after landing, s
AIR_CONTROL = 0.35    # fraction of normal acceleration available mid-air

LIE_SEQ = ["stand", "crouch", "sit", "recline", "lie"]


class Player:
    def __init__(self, x, world):
        self.x = float(x)
        self.y = world.path_y(x) + FOOT_Y
        self.vx = 0.0
        self.dir = "right"
        self.dist = 0.0           # distance walked, drives the walk cycle
        self.idle = 0.0
        self.t = 0.0
        self.state = "lying"      # lying | rising | standing | walking | settling
        self.seq_i = len(LIE_SEQ) - 1
        self.seq_t = 0.0
        self.steps = []           # footstep events (x, y, dir) for this frame
        self.z = 0.0              # height above the ground while jumping
        self.vz = 0.0
        self.jump = None          # None | "crouch" | "air" | "land"
        self.jump_t = 0.0
        self.events = []          # ("takeoff"|"land", x, y, speed) for effects

    # ------------------------------------------------------------ update
    def update(self, dt, keys_dx, world, jump_pressed=False):
        self.t += dt
        self.steps = []
        self.events = []
        want = keys_dx
        if self.state in ("lying", "settling") and (want or jump_pressed):
            self.state, self.seq_t = "rising", 0.0
            jump_pressed = False
        if jump_pressed and self.jump is None and self.state in ("standing", "walking"):
            self.jump, self.jump_t = "crouch", 0.0
            self.idle = 0.0
        if self.state == "settling":
            self._advance_seq(dt, +1)
            if self.seq_i == len(LIE_SEQ) - 1:
                self.state = "lying"
        elif self.state == "rising":
            self._advance_seq(dt, -1)
            if self.seq_i == 0:
                self.state = "standing"
        if self.state in ("lying", "rising", "settling"):
            want = 0

        if want:
            self.dir = "right" if want > 0 else "left"
        # slope: a little faster downhill, slower uphill
        slope = (world.path_y(self.x + 2) - world.path_y(self.x - 2)) / 4.0
        downhill = slope * want
        target = want * SPEED * (1.0 + 0.6 * max(-0.5, min(0.5, downhill)))
        rate = ACCEL if abs(target) > abs(self.vx) else DECEL
        if self.jump == "air":
            rate *= AIR_CONTROL                    # momentum carries him; only a little steering
        elif self.jump in ("crouch", "land"):
            rate *= 0.5
        dv = target - self.vx
        self.vx += max(-rate * dt, min(rate * dt, dv))
        self._update_jump(dt)
        prev = self.dist
        self.x += self.vx * dt
        self.dist += abs(self.vx) * dt
        self.y = world.path_y(self.x) + FOOT_Y

        # footsteps: a foot plants at walk frames 0 and 4
        if abs(self.vx) > 4 and self.jump is None:
            a, b = int(prev / STRIDE_PX), int(self.dist / STRIDE_PX)
            for f in range(a + 1, b + 1):
                if f % 4 == 0:
                    self.steps.append((self.x, self.y, 1 if self.vx > 0 else -1))

        if self.state in ("standing", "walking"):
            self.state = "walking" if abs(self.vx) > 2 or want else "standing"
            self.idle = 0.0 if self.state == "walking" or self.jump else self.idle + dt
            if self.state == "standing" and self.idle > SETTLE_AFTER:
                self.state, self.seq_t, self.seq_i = "settling", 0.0, 0

    def _update_jump(self, dt):
        if self.jump is None:
            return
        self.jump_t += dt
        if self.jump == "crouch" and self.jump_t >= ANTICIPATION:
            self.jump, self.vz = "air", -JUMP_V
            self.events.append(("takeoff", self.x, self.y, self.vx))
        elif self.jump == "air":
            self.vz += GRAVITY * dt
            self.z -= self.vz * dt
            if self.z <= 0.0:
                self.events.append(("land", self.x, self.y, abs(self.vz)))
                self.z, self.vz = 0.0, 0.0
                self.jump, self.jump_t = "land", 0.0
                self.vx *= 0.75                    # the landing eats some speed
        elif self.jump == "land" and self.jump_t >= LAND_TIME:
            self.jump = None

    def _advance_seq(self, dt, step):
        self.seq_t += dt
        while self.seq_t >= POSE_TIME:
            self.seq_t -= POSE_TIME
            self.seq_i = max(0, min(len(LIE_SEQ) - 1, self.seq_i + step))

    # ------------------------------------------------------------ drawing
    @property
    def lying_down(self):
        return self.state in ("lying", "settling", "rising") and self.seq_i >= 3

    def frame(self, frames):
        f = frames[self.dir]
        if self.jump == "crouch":
            return f["jump_crouch"][0]
        if self.jump == "air":
            return f["jump_rise"][0] if self.vz < -35 else f["jump_fall"][0]
        if self.jump == "land":
            return f["jump_land"][0]
        if self.state == "walking":
            return f["walk"][int(self.dist / STRIDE_PX) % 8]
        if self.state == "standing":
            return f["stand"][int(self.t / 0.9) % 2]          # slow breathing
        pose = LIE_SEQ[self.seq_i]
        if pose == "lie":
            return f["lie"][int(self.t / 1.3) % 2]
        return f[pose][0]
