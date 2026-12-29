"""Draws assets/icon.ico. Run with: python scripts/make-icon.py (needs Pillow)."""
from pathlib import Path

from PIL import Image, ImageDraw

SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
SCALE = 8
BODY_TOP = (58, 61, 70)
BODY_BOTTOM = (22, 23, 28)
OUTPUT = Path(__file__).parent.parent / "assets" / "icon.ico"


def vertical_gradient(width, height, top, bottom):
    column = Image.new("RGB", (1, height))
    for y in range(height):
        t = y / (height - 1)
        column.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    return column.resize((width, height))


def draw(size):
    n = size * SCALE
    small = size <= 24
    margin = 0 if small else n * 0.045
    box = (margin, margin, n - 1 - margin, n - 1 - margin)
    bar = n * (0.22 if small else 0.235)

    mask = Image.new("L", (n, n), 0)
    ImageDraw.Draw(mask).rounded_rectangle(box, radius=n * 0.15, fill=255)

    face = Image.new("RGB", (n, n), BODY_TOP)
    body_top = round(bar)
    face.paste(vertical_gradient(n, n - body_top, BODY_TOP, BODY_BOTTOM), (0, body_top))
    pen = ImageDraw.Draw(face)
    pen.rectangle((0, 0, n, bar), fill=(118, 124, 138))
    tab = (n * 0.14, n * 0.115, n * 0.5, bar)
    pen.rounded_rectangle(tab, radius=n * 0.035, fill=BODY_TOP, corners=(True, True, False, False))

    stroke = n * (0.11 if small else 0.085)
    left, middle, top, bottom = n * 0.22, n * 0.43, n * 0.40, n * 0.76
    center = (top + bottom) / 2
    points = [(left, top), (middle, center), (left, bottom)]
    pen.line(points, fill="white", width=round(stroke), joint="curve")
    for x, y in points:
        pen.ellipse((x - stroke / 2, y - stroke / 2, x + stroke / 2, y + stroke / 2), fill="white")
    pen.rounded_rectangle(
        (n * 0.52, bottom - stroke / 2, n * 0.79, bottom + stroke / 2), radius=stroke / 2, fill="white"
    )

    icon = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    icon.paste(face, (0, 0), mask)
    return icon.resize((size, size), Image.LANCZOS)


images = [draw(size) for size in SIZES]
OUTPUT.parent.mkdir(exist_ok=True)
images[-1].save(OUTPUT, sizes=[(size, size) for size in SIZES], append_images=images[:-1])
