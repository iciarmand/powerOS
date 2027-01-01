#!/usr/bin/env python3
"""Generate the powerOS logo and installer branding images in base/logo/
from the source logo poweros-dark-ribbon-logo.png (repo root)."""
import base64
import io
import os
from PIL import Image, ImageDraw

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SRC = os.path.join(ROOT, "poweros-dark-ribbon-logo.png")
OUT = os.path.join(ROOT, "base", "logo")

SIZES = [16, 22, 24, 32, 36, 48, 64, 96, 128, 256, 512]

# Warm palette taken from the logo.
BG_TOP = (24, 14, 13, 255)
BG_BOTTOM = (38, 23, 21, 255)
ACCENT = (238, 107, 71, 255)
SIDEBAR_LOGO_HEIGHT = 32
GDM_LOGO_HEIGHT = 48

# Background color of the source image and alpha ramp for the cutout.
BG = (38, 22, 20)
ALPHA_LO = 75
ALPHA_HI = 190


def cutout(src):
    """Remove the dark background and return RGBA with clean edges."""
    src = src.convert("RGB")
    out = Image.new("RGBA", src.size)
    sp = src.load()
    op = out.load()
    for y in range(src.height):
        for x in range(src.width):
            r, g, b = sp[x, y]
            mx = max(r, g, b)
            if mx <= ALPHA_LO:
                op[x, y] = (0, 0, 0, 0)
                continue
            a = 255 if mx >= ALPHA_HI else int((mx - ALPHA_LO) * 255 / (ALPHA_HI - ALPHA_LO))
            if a == 255:
                op[x, y] = (r, g, b, 255)
            else:
                k = a / 255.0
                f = 1.0 / k
                op[x, y] = (
                    max(0, min(255, int((r - BG[0] * (1 - k)) * f))),
                    max(0, min(255, int((g - BG[1] * (1 - k)) * f))),
                    max(0, min(255, int((b - BG[2] * (1 - k)) * f))),
                    a,
                )
    return out


def split_logo(logo):
    """Split the cutout logo into the P mark and the powerOS wordmark."""
    alpha = logo.getchannel("A").point(lambda a: 255 if a > 32 else 0)
    rows = []
    for y in range(logo.height):
        if alpha.crop((0, y, logo.width, y + 1)).getbbox():
            rows.append(y)
    runs = []
    start = prev = rows[0]
    for y in rows[1:]:
        if y != prev + 1:
            runs.append((start, prev))
            start = y
        prev = y
    runs.append((start, prev))
    boxes = []
    for y0, y1 in runs:
        box = alpha.crop((0, y0, logo.width, y1 + 1)).getbbox()
        boxes.append((box[0], y0, box[2], y1 + 1))
    return logo.crop(boxes[0]), logo.crop(boxes[-1]), boxes


def square(img, pad=0.06):
    """Center an image on a transparent square canvas with padding."""
    side = max(img.width, img.height)
    canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    canvas.alpha_composite(img, ((side - img.width) // 2, (side - img.height) // 2))
    p = int(side * pad)
    out = Image.new("RGBA", (side + 2 * p, side + 2 * p), (0, 0, 0, 0))
    out.alpha_composite(canvas, (p, p))
    return out


def resize(img, size):
    return img.resize((size, size), Image.LANCZOS)


def sidebar_logo(mark, word, height=SIDEBAR_LOGO_HEIGHT):
    """Place the P mark left of the wordmark on a transparent background."""
    gap = max(2, height // 4)
    m = mark.resize((max(1, round(mark.width * height / mark.height)), height), Image.LANCZOS)
    w = word.resize((round(word.width * height / word.height), height), Image.LANCZOS)
    img = Image.new("RGBA", (m.width + gap + w.width, height), (0, 0, 0, 0))
    img.alpha_composite(m, (0, 0))
    img.alpha_composite(w, (m.width + gap, 0))
    return img


def gradient_bg(width, height, top, bottom):
    img = Image.new("RGBA", (width, height))
    px = img.load()
    for y in range(height):
        t = y / max(height - 1, 1)
        c = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(4))
        for x in range(width):
            px[x, y] = c
    return img


def draw_sidebar_bg(icon, width=240, height=1200):
    img = gradient_bg(width, height, BG_TOP, BG_BOTTOM)
    overlay = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    for i in range(-height, width + height, 48):
        d.line([(i, 0), (i + height, height)], fill=(ACCENT[0], ACCENT[1], ACCENT[2], 20), width=2)
    mark = icon.resize((200, 200), Image.LANCZOS)
    alpha = mark.getchannel("A").point(lambda a: int(a * 0.10))
    mark.putalpha(alpha)
    img.alpha_composite(mark, ((width - 200) // 2, height - 280))
    img.alpha_composite(overlay)
    return img.convert("RGB")


def draw_topbar_bg(width=1920, height=132):
    img = gradient_bg(width, height, BG_TOP, BG_BOTTOM).convert("RGB")
    d = ImageDraw.Draw(img)
    d.rectangle([0, height - 4, width, height - 1], fill=ACCENT)
    return img


def svg_from_png(png):
    """Wrap a PNG image in an SVG with embedded data."""
    buf = io.BytesIO()
    png.save(buf, format="PNG", optimize=True)
    data = base64.b64encode(buf.getvalue()).decode("ascii")
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" '
        'width="256" height="256">\n'
        '  <title>powerOS</title>\n'
        f'  <image width="256" height="256" href="data:image/png;base64,{data}"/>\n'
        '</svg>\n'
    )


def main():
    os.makedirs(OUT, exist_ok=True)
    logo = cutout(Image.open(SRC))
    mark, word, boxes = split_logo(logo)

    icon_sq = square(mark)
    full = logo.crop((
        min(b[0] for b in boxes),
        min(b[1] for b in boxes),
        max(b[2] for b in boxes),
        max(b[3] for b in boxes),
    ))
    full_sq = square(full)
    icon256 = resize(icon_sq, 256)
    full128 = resize(full_sq, 128)
    full256 = resize(full_sq, 256)

    for size in SIZES:
        resize(icon_sq, size).save(os.path.join(OUT, f"poweros-logo-{size}.png"), optimize=True)

    # Names used by the Anaconda installer, centos-logos and the desktop.
    full256.save(os.path.join(OUT, "poweros-logo.png"), optimize=True)
    full256.save(os.path.join(OUT, "fedora-logo.png"), optimize=True)
    full128.save(os.path.join(OUT, "fedora-logo-small.png"), optimize=True)
    full256.save(os.path.join(OUT, "fedora-gdm-logo.png"), optimize=True)
    full256.save(os.path.join(OUT, "fedora-logo-sprite.png"), optimize=True)
    full256.save(os.path.join(OUT, "system-logo-white.png"), optimize=True)
    full128.save(os.path.join(OUT, "bootlogo_128.png"), optimize=True)
    full256.save(os.path.join(OUT, "bootlogo_256.png"), optimize=True)
    full256.save(
        os.path.join(OUT, "fedora-logo.ico"),
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )

    svg = svg_from_png(full256)
    with open(os.path.join(OUT, "poweros-logo.svg"), "w", encoding="utf8") as f:
        f.write(svg)
    for name in ("fedora_logo.svg", "fedora_logo_darkbackground.svg",
                 "fedora_logo_lightbackground.svg", "fedora-logo-sprite.svg"):
        with open(os.path.join(OUT, name), "w", encoding="utf8") as f:
            f.write(svg)

    sidebar_logo(mark, word).save(os.path.join(OUT, "sidebar-logo.png"), optimize=True)
    # Wide lockup for the GDM login screen and other dark backgrounds.
    sidebar_logo(mark, word, height=GDM_LOGO_HEIGHT).save(
        os.path.join(OUT, "poweros-gdm-logo.png"), optimize=True
    )
    draw_sidebar_bg(icon256).save(os.path.join(OUT, "sidebar-bg.png"), optimize=True)
    draw_topbar_bg().save(os.path.join(OUT, "topbar-bg.png"), optimize=True)
    print(f"wrote logo assets to {os.path.normpath(OUT)}")


if __name__ == "__main__":
    main()
