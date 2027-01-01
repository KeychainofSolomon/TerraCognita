"""Drafts of one flame, outside the engine: the cave lab torch's make (one
outline, a drop pushed aside by noise that travels upward, three flat colours
nested from the edge inward), carried into the round and made to grow."""
import numpy as np
from PIL import Image, ImageDraw

def hsh(ix, iy):
    x = (ix * 0.1031) % 1.0; y = (iy * 0.1030) % 1.0
    d = x * (y + 33.33) + y * (x + 33.33)
    x = x + d; y = y + d
    return ((x + y) * x) % 1.0

def noise(x, y):
    ix = np.floor(x); iy = np.floor(y); fx = x - ix; fy = y - iy
    fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy)
    a = hsh(ix, iy); b = hsh(ix + 1, iy); c = hsh(ix, iy + 1); d = hsh(ix + 1, iy + 1)
    return (a + (b - a) * fx) * (1 - fy) + (c + (d - c) * fx) * fy

def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)

def tongues(H, wall=0.0, seed=1):
    """The tongues of a fire H metres tall: where each stands (x, z), how tall, how wide."""
    rng = np.random.RandomState(seed)
    out = [(0.0, 0.0, H, 1.0, 0.0)]
    n = int(np.clip(round((H / 0.5) ** 0.8), 0, 9))
    R = 0.22 * H
    for k in range(n):
        a = rng.rand() * 6.283; r = R * (0.5 + 0.6 * rng.rand())
        out.append((r * np.cos(a), r * np.sin(a), H * (0.45 + 0.4 * rng.rand()), 0.7 + 0.3 * rng.rand(), rng.rand() * 50))
    if wall > 0:
        out = []
        m = int(wall / (0.2 * H)) + 1
        for k in range(m):
            x = -wall / 2 + wall * (k + 0.5) / m + (rng.rand() - 0.5) * 0.2 * H
            out.append((x, (rng.rand() - 0.5) * 0.3 * H, H * (0.5 + 0.5 * rng.rand()), 1.2 + 0.5 * rng.rand(), rng.rand() * 50))
    return out

def frame(H, t, angle=0.0, wall=0.0, much=1.0, dab=None, view=None, px=4, seed=1):
    """A picture of the fire from the side: colours 0 none, 1 red coat, 2 orange body, 3 pale heart."""
    dab = dab or float(np.clip(H / 22, 0.015, 0.125))
    vw, vh = view or (max(1.3 * H, wall + 0.8 * H), 1.45 * H)
    nx, ny = int(vw / dab), int(vh / dab)
    u = (np.arange(nx) + 0.5) * dab - vw / 2
    y = (np.arange(ny) + 0.5) * dab
    U, Y = np.meshgrid(u, y)
    best = np.full(U.shape, -9.0); low = np.zeros(U.shape, bool); tone = np.ones(U.shape)
    pace = 2.6 / np.sqrt(max(H, 0.34) / 0.34)          # the taller, the slower
    ca, sa = np.cos(angle), np.sin(angle)
    for (tx, tz, th, tw, ph) in tongues(H, wall, seed):
        yy = Y / th
        tt = t * pace + ph
        # pushed aside by noise that travels upward, the more the higher
        w = noise((U / th) * 2.2 + ph, yy * 3 - tt) - .5 + .5 * (noise((U / th) * 5 + ph, yy * 7 - tt * 1.9) - .5)
        wz = noise(ph * 3.1, yy * 3 - tt * 1.1) - .5
        ax = tx + 1.15 * yy * th * 0.26 * (w * 2); az = tz + 1.15 * yy * th * 0.26 * (wz * 2)
        u0 = ax * ca + az * sa
        wide = 0.26 * th * tw * .62 * np.maximum(1 - yy, 0) ** .72 * sstep(-.35, .12, yy) * (.75 + .5 * much)
        f = 1 - np.abs(U - u0) / np.maximum(wide, 1e-3) - .5 * np.maximum(yy - .55 * much, 0)
        # its top is torn: gaps that open and go up with it
        tear = noise(ph * 7 + np.floor(U / (0.35 * th * 0.26 + 1e-3)) * 0.0, yy * 6 - tt * 2.4)
        f = f - 1.1 * sstep(0.55, 0.95, yy) * sstep(0.45, 0.75, tear)
        f = np.where(yy > 1, -9, f)
        better = f > best
        best = np.where(better, f, best); low = np.where(better, yy < .55, low); tone = np.where(better, 1 - .45 * yy, tone)
    band = np.where(best <= 0, 0, np.where((best > .62) & low, 3, np.where(best > .30, 2, 1)))
    cols = np.array([[.035, .03, .045], [.92, .20, .02], [1., .55, .10], [1., .90, .52]])
    img = cols[band] * np.where(band[..., None] > 0, (tone * (.55 + .75 * much))[..., None], 1.0)
    img = (np.clip(img, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8)[::-1]
    return Image.fromarray(img).resize((nx * px, ny * px), Image.NEAREST), dab

def label(im, text):
    d = ImageDraw.Draw(im); d.text((4, 3), text, fill=(210, 200, 180)); return im

if __name__ == "__main__":
    import sys
    out = sys.argv[1] if len(sys.argv) > 1 else "/tmp/tt"
    # 1. one fire that grows: from a lick to a blaze, one camera
    frames = []
    for k in range(72):
        t = k / 12
        H = 0.25 * (8.0 / 0.25) ** min(1, t / 5.2)
        im, _ = frame(H, t, view=(9.0, 10.5), dab=0.125, px=5)
        d = ImageDraw.Draw(im); d.line([(8, im.height - 8), (8, im.height - 8 - int(1.8 / 0.125 * 5))], fill=(120, 160, 120), width=3)
        frames.append(label(im, f"{H:4.1f} m tall   (green bar: a person, 1.8 m)"))
    frames[0].save(f"{out}/draft-growing-flame.gif", save_all=True, append_images=frames[1:], duration=83, loop=0)
    # 2. stages side by side, each at its own scale, in motion
    stages = [(0.34, "torch 0.34 m"), (1.0, "campfire 1 m"), (2.5, "grass fire 2.5 m"), (6.0, "brush 6 m"), (14.0, "crown fire 14 m")]
    frames = []
    for k in range(36):
        row = []
        for H, name in stages:
            im, dab = frame(H, k / 12, px=1)
            im = im.resize((200, int(200 * im.height / im.width)), Image.NEAREST)
            row.append(label(im, name))
        hgt = max(i.height for i in row); strip = Image.new("RGB", (204 * len(row), hgt), (9, 8, 11))
        for i, im in enumerate(row): strip.paste(im, (204 * i, hgt - im.height))
        frames.append(strip)
    frames[0].save(f"{out}/draft-flame-stages.gif", save_all=True, append_images=frames[1:], duration=83, loop=0)
    frames[6].save(f"{out}/draft-flame-stages.png")
    # 3. the same fire from four sides, and a wall of fire
    frames = []
    for k in range(36):
        row = [label(frame(3.0, k / 12, angle=a, px=4, dab=0.125)[0], f"from {int(np.degrees(a))} degrees") for a in (0, 0.785, 1.571, 2.356)]
        strip = Image.new("RGB", (sum(i.width + 4 for i in row), row[0].height), (9, 8, 11)); x = 0
        for im in row: strip.paste(im, (x, 0)); x += im.width + 4
        frames.append(strip)
    frames[0].save(f"{out}/draft-flame-turnaround.gif", save_all=True, append_images=frames[1:], duration=83, loop=0)
    frames = [label(frame(3.0, k / 12, wall=14.0, px=4, dab=0.125)[0], "a fierce front: 14 m of it, 3 m tall, closed into one") for k in range(36)]
    frames[0].save(f"{out}/draft-flame-wall.gif", save_all=True, append_images=frames[1:], duration=83, loop=0)
    frames[6].save(f"{out}/draft-flame-wall.png")
