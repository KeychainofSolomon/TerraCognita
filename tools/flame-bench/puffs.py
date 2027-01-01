"""Mock-up after a free fire effect for games (its make, done over by us):
a fire is some thirty soft round puffs that rise ever faster; each is cut to
a ragged shape by unevenness that lies in the world and streams upward
through them all; each has a crisp edge; young ones are bright yellow and
full, old ones dark red and eaten thin; and a bright core sits at the foot."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

def h2(ix, iy, k):
    return (np.sin(ix * 127.1 + iy * 311.7 + k * 74.7) * 43758.5453) % 1.0

def cells(x, y):
    """Unevenness in cells: dark in their middles, bright on the ridges between, 0..1."""
    ix = np.floor(x); iy = np.floor(y); best = np.full(x.shape, 9.0)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            cx = ix + dx + h2(ix + dx, iy + dy, 1); cy = iy + dy + h2(ix + dx, iy + dy, 2)
            best = np.minimum(best, (x - cx) ** 2 + (y - cy) ** 2)
    return np.clip(np.sqrt(best) * 1.45, 0, 1)

def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)

YOUNG = np.array([1.0, 0.72, 0.29]); OLD = np.array([0.69, 0.0, 0.18])

def fire(W, H, t, fires, scale, wind=0.0, many=32, seed=5):
    """fires: list of (x, size). scale: metres across the picture's height."""
    px = scale / H
    X, Y = np.meshgrid((np.arange(W) - W / 2 + 0.5) * px, (H - np.arange(H) - 0.5) * px)
    img = np.zeros((H, W, 3)); img[:] = np.array([0.03, 0.032, 0.05])
    glow = np.zeros((H, W, 3))
    rng = np.random.RandomState(seed)
    puffs = []
    s0 = 4.5 / fires[0][1]
    WARPX = 1.1 * np.sin(Y * s0 * 0.45 - t * 1.3 + X * s0 * 0.3) + 0.6 * np.sin(Y * s0 * 1.1 - t * 2.9 + 2.0)
    WARPY = 0.7 * np.sin(X * s0 * 0.6 + t * 0.7)
    for (fx, size) in fires:
        for k in range(many):
            life = 0.8 + 0.4 * rng.rand(); born = rng.rand() * life
            age = ((t + born) % life) / life
            sx = fx + (rng.rand() - 0.5) * 0.7 * size; drift = (rng.rand() - 0.5) * 0.35 * size
            tt = age * life
            up = min(2.0 * tt * tt, 2.0 * tt) * size * 1.15         # ever faster, to a limit
            puffs.append((age, sx + drift * age + wind * up, 0.18 * size + up, 0.5 * size * (0.8 + 0.5 * rng.rand()), size))
    # the unevenness lies in the world and streams upward, and is itself pushed about
    for (age, cx, cy, r, size) in sorted(puffs, key=lambda p: -p[0]):
        alpha = np.interp(age, [0, 0.05, 0.43, 1.0], [0, 1, 1, 0])
        d = np.sqrt((X - cx) ** 2 + (Y - cy) ** 2) / r
        mask = np.maximum((1 - d) - (1 - alpha), 0)
        if mask.max() <= 0: continue
        s = 4.5 / size
        n = cells(X * s + WARPX, (Y - t * 1.0 * size) * s * 0.7 + WARPY)
        value = n * mask + mask ** 4 * alpha ** 8
        a = smooth(0.2, 0.28, value)                              # a crisp edge
        col = (YOUNG + (OLD - YOUNG) * age) * 1.5 * (1 - age)
        img = img * (1 - a[..., None]) + np.clip(col, 0, 1.6) * a[..., None]
        glow += a[..., None] * col * 0.5
    for (fx, size) in fires:                                       # the bright core at the foot
        d = np.sqrt((X - fx) ** 2 + ((Y - 0.32 * size) / 1.3) ** 2) / (0.5 * size)
        n = cells(X * 4.5 / size + WARPX, (Y - t * 1.0 * size) * 4.5 / size * 0.7 + WARPY)
        a = smooth(0.2, 0.28, (np.maximum(1 - d, 0) * 4 - (1 - n)) / 4)
        img = img * (1 - a[..., None]) + np.array([1.0, 0.80, 0.38]) * 1.15 * a[..., None]
    g = Image.fromarray((np.clip(glow, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(W / 9))
    img = img + 0.5 * np.asarray(g, float) / 255
    return Image.fromarray((np.clip(img, 0, 1) ** (1 / 1.3) * 255).astype(np.uint8))

if __name__ == "__main__":
    W, H = 210, 290; frames = []
    for k in range(20):
        t = k / 12
        a = fire(W, H, t, [(0.0, 0.3)], 1.1, many=24)
        b = fire(W, H, t, [(0.0, 1.0)], 3.4)
        c = fire(W, H, t, [(x, 1.5 + 0.5 * ((i * 7) % 3)) for i, x in enumerate(np.linspace(-3.2, 3.2, 6))], 6.5, wind=0.12, many=22)
        strip = Image.new("RGB", (W * 3 + 8, H)); strip.paste(a, (0, 0)); strip.paste(b, (W + 4, 0)); strip.paste(c, (2 * W + 8, 0))
        d = ImageDraw.Draw(strip)
        for i, n in enumerate(["torch", "campfire", "fire line in a breeze"]): d.text((i * (W + 4) + 6, 5), n, fill=(200, 190, 170))
        frames.append(strip)
    frames[0].save("/tmp/tt/mockup-puff-fire.gif", save_all=True, append_images=frames[1:], duration=83, loop=0)
    frames[5].save("/tmp/tt/mockup-puff-fire.png")
