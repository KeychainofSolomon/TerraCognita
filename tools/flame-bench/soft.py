"""Quick mock-up: smooth, glowing fire as modern games draw it (no squares)."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

def hsh(ix, iy):
    x = (ix * 0.1031) % 1.0; y = (iy * 0.1030) % 1.0
    d = x * (y + 33.33) + y * (x + 33.33); x = x + d; y = y + d
    return ((x + y) * x) % 1.0
def noise(x, y):
    ix = np.floor(x); iy = np.floor(y); fx = x - ix; fy = y - iy
    fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy)
    a = hsh(ix, iy); b = hsh(ix + 1, iy); c = hsh(ix, iy + 1); d = hsh(ix + 1, iy + 1)
    return (a + (b - a) * fx) * (1 - fy) + (c + (d - c) * fx) * fy
def fbm(x, y):
    return 0.55 * noise(x, y) + 0.3 * noise(x * 2.1 + 5, y * 2.1) + 0.15 * noise(x * 4.3 + 9, y * 4.3)
def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)

def ramp(v):
    """heat 0..1 -> colour: out to deep red, orange, yellow, near white."""
    stops = np.array([[0, 0, 0], [0.55, 0.05, 0.0], [1.0, 0.32, 0.02], [1.0, 0.72, 0.18], [1.0, 0.97, 0.75]])
    pos = np.array([0.0, 0.25, 0.5, 0.75, 1.0])
    out = np.zeros(v.shape + (3,))
    for c in range(3): out[..., c] = np.interp(v, pos, stops[:, c])
    return out

def fire(W, H, t, tongues, wind=0.0):
    u = (np.arange(W) + 0.5) / W * 2 - 1; y = 1 - (np.arange(H) + 0.5) / H
    U, Y = np.meshgrid(u * W / H, y)
    heat = np.zeros(U.shape)
    for (x0, h, w, ph) in tongues:
        yy = Y / h; tt = t * 1.6 + ph
        # the whole body sways and ripples upward: smooth, flowing
        sway = (fbm(ph, yy * 1.6 - tt) - 0.5) * 0.55 * yy * h + wind * yy * yy * h
        rip = (fbm(U * 5 + ph, yy * 5 - tt * 2.2) - 0.5) * 0.22 * (0.2 + yy) * w
        wide = w * np.maximum(1 - yy, 0) ** 0.8 * sstep(-0.25, 0.15, yy) * (1 + 0.25 * np.sin(yy * 9 - tt * 5 + ph))
        d = np.abs(U - x0 - sway + rip) / np.maximum(wide, 1e-3)
        body = np.clip(1 - d, 0, 1) ** 0.8
        # licks break off near the top
        lick = fbm(U * 6 + ph * 3, yy * 4 - tt * 2.6)
        body *= 1 - sstep(0.55, 1.0, yy) * sstep(0.35, 0.65, lick)
        body *= sstep(1.02, 0.85, yy)
        heat = np.maximum(heat, body * (1.05 - 0.45 * np.clip(yy, 0, 1)))
    return heat

def picture(W, H, t, tongues, wind=0.0, sparks=14, seed=3):
    heat = fire(W, H, t, tongues, wind)
    col = ramp(np.clip(heat * 1.25, 0, 1)) * sstep(0.02, 0.22, heat)[..., None]
    img = Image.fromarray((np.clip(col, 0, 1) * 255).astype(np.uint8))
    # glow: the fire lights the air about it
    glow = np.asarray(img.filter(ImageFilter.GaussianBlur(W / 14)), float) / 255
    halo = np.asarray(img.filter(ImageFilter.GaussianBlur(W / 5)), float) / 255
    out = np.asarray(img, float) / 255 + 0.55 * glow + 0.5 * halo
    # sparks: small soft points that rise, drift and go out
    rng = np.random.RandomState(seed); d = np.zeros((H, W, 3))
    for k in range(sparks):
        life = (t * (0.35 + 0.3 * rng.rand()) + rng.rand()) % 1.0
        x = W / 2 + (rng.rand() - 0.5) * W * 0.25 + np.sin(life * 6 + k) * W * 0.05 + wind * life * W * 0.5
        yv = H * (0.75 - life * (0.55 + 0.3 * rng.rand()))
        r = max(1.2, W / 170); b = (1 - life) ** 1.5
        yy, xx = np.ogrid[:H, :W]; m = np.exp(-((xx - x) ** 2 + (yy - yv) ** 2) / (2 * r * r))
        d += m[..., None] * np.array([1.0, 0.6, 0.2]) * b * 1.4
    out += d
    bg = np.array([0.025, 0.028, 0.045]) * (1 - 0.5 * (np.arange(H) / H))[:, None, None]
    out = np.clip(bg + out, 0, 1) ** (1 / 1.15)
    return Image.fromarray((out * 255).astype(np.uint8))

if __name__ == "__main__":
    W, H = 300, 380
    camp = [(0.0, 0.62, 0.20, 1.0), (-0.13, 0.42, 0.13, 7.3), (0.14, 0.47, 0.14, 13.9), (-0.04, 0.50, 0.12, 21.0), (0.06, 0.36, 0.11, 33.0)]
    torch = [(0.0, 0.40, 0.085, 2.0), (0.02, 0.30, 0.06, 9.0)]
    big = [(x, 0.45 + 0.35 * ((k * 37) % 10) / 10, 0.16 + 0.05 * ((k * 13) % 5) / 5, k * 6.1) for k, x in enumerate(np.linspace(-0.55, 0.55, 9))]
    frames = []
    for k in range(40):
        t = k / 12
        a = picture(W, H, t, torch, sparks=6); b = picture(W, H, t, camp); c = picture(W, H, t, big, wind=0.12, sparks=22)
        strip = Image.new("RGB", (W * 3 + 8, H)); strip.paste(a, (0, 0)); strip.paste(b, (W + 4, 0)); strip.paste(c, (2 * W + 8, 0))
        dr = ImageDraw.Draw(strip)
        for i, n in enumerate(["torch", "campfire", "fire line in a breeze"]): dr.text((i * (W + 4) + 6, 5), n, fill=(200, 190, 170))
        frames.append(strip)
    frames[0].save("/tmp/tt/mockup-smooth-fire.gif", save_all=True, append_images=frames[1:], duration=83, loop=0)
    frames[8].save("/tmp/tt/mockup-smooth-fire.png")
