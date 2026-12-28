"""Generate the minimalist red calculator icon (multi-size .ico + previews)."""
import io, os, struct, sys
from PIL import Image, ImageDraw

S = 4                      # supersample factor (draw at 1024, downsample)
N = 256 * S
import tempfile
TMP = os.path.join(tempfile.gettempdir(), "opencode")
OUT_ICO = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets", "icon.ico")

# ---- palette sampled from the previous icon (same tones) ----
GRAD = [
    (0.00, (0xf9, 0x69, 0x6e)),   # light coral red (top highlight tone)
    (0.36, (0xef, 0x45, 0x44)),   # mid red
    (0.68, (0xe6, 0x38, 0x33)),   # body red
    (1.00, (0xda, 0x2c, 0x20)),   # deep red (bottom)
]
DISPLAY = (0xff, 0xff, 0xff, 255)
BAR = (0xf6, 0x3a, 0x42, 255)       # display bar red
KEY = (0xff, 0xff, 0xff, 86)        # translucent white keys (same alpha as before)
YELLOW = (0xfb, 0xbf, 0x24, 255)    # accent key

def sc(*v):
    return [round(x * S) for x in v]

def gradient(width, height):
    img = Image.new("RGB", (1, height))
    px = img.load()
    for y in range(height):
        t = y / (height - 1)
        for i in range(len(GRAD) - 1):
            t0, c0 = GRAD[i]; t1, c1 = GRAD[i + 1]
            if t <= t1:
                f = (t - t0) / (t1 - t0)
                px[0, y] = tuple(round(c0[k] + (c1[k] - c0[k]) * f) for k in range(3))
                break
    return img.resize((width, height), Image.BILINEAR)

# ---- body: rounded square with smooth vertical red gradient ----
body_box = sc(10, 8, 246, 248)
radius = 56 * S
mask = Image.new("L", (N, N), 0)
ImageDraw.Draw(mask).rounded_rectangle(body_box, radius=radius, fill=255)
img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
grad = gradient(N, N).convert("RGBA")
img.paste(grad, (0, 0), mask)

ov = Image.new("RGBA", (N, N), (0, 0, 0, 0))
d = ImageDraw.Draw(ov)

# ---- display: white rounded bar + red pill ----
d.rounded_rectangle(sc(44, 40, 212, 82), radius=13 * S, fill=DISPLAY)
d.rounded_rectangle(sc(128, 55, 196, 67), radius=6 * S, fill=BAR)

# ---- keys: 3 x 2 flat grid, 5 translucent white + 1 yellow ----
kx = [44, 104, 164]
kw = 48
ky = [100, 166]
kh = 50
kr = 12 * S
for r, y in enumerate(ky):
    for c, x in enumerate(kx):
        fill = YELLOW if (r == 1 and c == 2) else KEY
        d.rounded_rectangle(sc(x, y, x + kw, y + kh), radius=kr, fill=fill)

img = Image.alpha_composite(img, ov)

# ---- contact-sheet preview from 1024 ----
img.resize((256, 256), Image.LANCZOS).save(os.path.join(TMP, "icon_min_256.png"))

# ---- multi-size ico ----
sizes = [16, 24, 32, 48, 64, 128, 256]
frames = []
for sz in sizes:
    fr = img.resize((sz, sz), Image.LANCZOS)
    bio = io.BytesIO(); fr.save(bio, format="PNG")
    frames.append((sz, bio.getvalue()))
count = len(frames)
header = struct.pack("<HHH", 0, 1, count)
entries = b""; data = b""; offset = 6 + 16 * count
for sz, png in frames:
    b = 0 if sz >= 256 else sz
    entries += struct.pack("<BBBBHHII", b, b, 0, 0, 1, 32, len(png), offset)
    data += png; offset += len(png)
ico = header + entries + data
out = sys.argv[1] if len(sys.argv) > 1 else OUT_ICO
open(out, "wb").write(ico)
print("wrote", out, len(ico), "sizes", sizes)

# preview sheet: all sizes upscaled on checkerboard-ish light/dark split
sheet = Image.new("RGBA", (256 + 16 + 128, 256 + 16 + 64 + 16 + 32 + 16), (40, 42, 48, 255))
y0 = 8
sheet.alpha_composite(img.resize((256, 256), Image.LANCZOS), (8, y0)); y0 += 264
x = 8
for sz in (64, 48, 32, 24, 16):
    fr = img.resize((sz, sz), Image.LANCZOS)
    sheet.alpha_composite(fr, (x, y0))
    x += sz + 8
sheet.save(os.path.join(TMP, "icon_min_sheet.png"))
for sz in (16, 32, 48):
    fr = img.resize((sz, sz), Image.LANCZOS)
    fr.resize((sz * (192 // sz),) * 2, Image.NEAREST).save(os.path.join(TMP, f"icon_min_{sz}_x.png"))
