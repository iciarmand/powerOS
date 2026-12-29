#!/usr/bin/env python3
"""Generate the powerOS logo and installer branding images in base/logo/."""
import os
from PIL import Image, ImageDraw, ImageFont

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "base", "logo")
NAVY = (15, 39, 66, 255)
NAVY_DARK = (10, 25, 45, 255)
CYAN = (56, 189, 248, 255)
WHITE = (248, 250, 252, 255)
FONT_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

SIZES = [16, 22, 24, 32, 36, 48, 64, 96, 128, 256, 512]


def draw_icon(size):
    """Draw the powerOS icon: a power symbol on a navy circle."""
    ss = 4
    s = max(size, 32) * ss
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    m = 0.03 * s
    d.ellipse([m, m, s - m, s - m], fill=NAVY)
    cx = cy = s / 2
    r = 0.28 * s
    w = 0.105 * s
    box = [cx - r, cy - r, cx + r, cy + r]
    d.arc(box, start=306, end=594, fill=CYAN, width=int(w))
    bx = 0.075 * s
    y1, y2 = cy - 0.47 * s, cy - 0.04 * s
    d.rounded_rectangle([cx - bx, y1, cx + bx, y2], radius=bx, fill=CYAN)
    return img.resize((size, size), Image.LANCZOS)


def draw_wordmark(width, height, text_color=WHITE, accent=CYAN):
    """Draw the powerOS icon plus wordmark on a transparent background."""
    img = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    icon = draw_icon(height - 4)
    img.alpha_composite(icon, (2, 2))
    x = height + 6
    max_w = width - x - 2
    for fs in range(height - 6, 8, -1):
        font = ImageFont.truetype(FONT_BOLD, fs)
        w1 = d.textlength("power", font=font)
        w2 = d.textlength("OS", font=font)
        if w1 + w2 <= max_w:
            break
    asc, desc = font.getmetrics()
    y = (height - (asc + desc)) // 2
    d.text((x, y), "power", font=font, fill=text_color)
    d.text((x + w1, y), "OS", font=font, fill=accent)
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


def draw_sidebar_bg(width=240, height=1200):
    img = gradient_bg(width, height, NAVY_DARK, NAVY)
    overlay = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    for i in range(-height, width + height, 48):
        d.line([(i, 0), (i + height, height)], fill=(56, 189, 248, 14), width=2)
    mark = draw_icon(200)
    alpha = mark.getchannel("A").point(lambda a: int(a * 0.10))
    mark.putalpha(alpha)
    img.alpha_composite(mark, ((width - 200) // 2, height - 280))
    img.alpha_composite(overlay)
    return img.convert("RGB")


def draw_topbar_bg(width=1920, height=132):
    img = gradient_bg(width, height, NAVY_DARK, NAVY).convert("RGB")
    d = ImageDraw.Draw(img)
    d.rectangle([0, height - 4, width, height - 1], fill=CYAN)
    return img


SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <title>powerOS</title>
  <circle cx="128" cy="128" r="120" fill="#0f2742"/>
  <path d="M 173.6 69.7 A 74 74 0 1 1 82.4 69.7" fill="none" stroke="#38bdf8" stroke-width="27" stroke-linecap="round"/>
  <line x1="128" y1="39" x2="128" y2="123" stroke="#38bdf8" stroke-width="27" stroke-linecap="round"/>
</svg>
"""


def main():
    os.makedirs(OUT, exist_ok=True)
    for size in SIZES:
        draw_icon(size).save(os.path.join(OUT, f"poweros-logo-{size}.png"), optimize=True)

    with open(os.path.join(OUT, "poweros-logo.svg"), "w", encoding="utf8") as f:
        f.write(SVG)

    # Names used by the Anaconda installer, centos-logos and the desktop.
    draw_icon(256).save(os.path.join(OUT, "poweros-logo.png"), optimize=True)
    draw_icon(256).save(os.path.join(OUT, "fedora-logo.png"), optimize=True)
    draw_icon(64).save(os.path.join(OUT, "fedora-logo-small.png"), optimize=True)
    draw_icon(256).save(os.path.join(OUT, "fedora-gdm-logo.png"), optimize=True)
    draw_icon(256).save(os.path.join(OUT, "fedora-logo-sprite.png"), optimize=True)
    draw_icon(256).save(os.path.join(OUT, "system-logo-white.png"), optimize=True)
    draw_icon(128).save(os.path.join(OUT, "bootlogo_128.png"), optimize=True)
    draw_icon(256).save(os.path.join(OUT, "bootlogo_256.png"), optimize=True)
    draw_icon(256).save(
        os.path.join(OUT, "fedora-logo.ico"),
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    for name in ("fedora_logo.svg", "fedora_logo_darkbackground.svg",
                 "fedora_logo_lightbackground.svg", "fedora-logo-sprite.svg"):
        with open(os.path.join(OUT, name), "w", encoding="utf8") as f:
            f.write(SVG)

    draw_wordmark(122, 32).save(os.path.join(OUT, "sidebar-logo.png"), optimize=True)
    draw_sidebar_bg().save(os.path.join(OUT, "sidebar-bg.png"), optimize=True)
    draw_topbar_bg().save(os.path.join(OUT, "topbar-bg.png"), optimize=True)
    print(f"wrote logo assets to {os.path.normpath(OUT)}")


if __name__ == "__main__":
    main()
