"""Draws assets/terminal.ico. Run with: python scripts/make-icon.py (needs Pillow).

Windows caches icons: run "npm run register" after changing the drawing.
"""
from pathlib import Path

from PIL import Image, ImageDraw

SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
SCALE = 8
BODY_TOP = (72, 75, 82)
BODY_BOTTOM = (46, 48, 54)
TABS = [(0, 0.345, (204, 208, 216)), (0.345, 0.67, (150, 155, 166)), (0.67, 1, (100, 105, 117))]
GLYPH = (240, 242, 246)
OUTPUT = Path(__file__).parent.parent / "assets" / "terminal.ico"


def vertical_gradient(width, height, top, bottom):
    column = Image.new("RGB", (1, height))
    for y in range(height):
        t = y / (height - 1)
        column.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    return column.resize((width, height))


def draw(size):
    n = size * SCALE
    small = size <= 24
    # The window is 4:3, with its edges on whole pixels at every size.
    top = round(size * 0.125) * SCALE
    bottom = n - top
    bar = top + max(2, round(size * 0.125)) * SCALE

    mask = Image.new("L", (n, n), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, top, n - 1, bottom - 1), radius=n * 0.045, fill=255)

    face = Image.new("RGB", (n, n))
    face.paste(vertical_gradient(n, bottom - bar, BODY_TOP, BODY_BOTTOM), (0, bar))
    pen = ImageDraw.Draw(face)
    for start, end, color in TABS:
        pen.rectangle((round(start * size) * SCALE, top, round(end * size) * SCALE - 1, bar - 1), fill=color)

    stroke = n * (0.115 if small else 0.095)
    left, tip, high, low = n * 0.17, n * 0.36, n * 0.40, n * 0.73
    points = [(left, high), (tip, (high + low) / 2), (left, low)]
    pen.line(points, fill=GLYPH, width=round(stroke), joint="curve")
    for x, y in points:
        pen.ellipse((x - stroke / 2, y - stroke / 2, x + stroke / 2, y + stroke / 2), fill=GLYPH)
    pen.rounded_rectangle((n * 0.47, low - stroke / 2, n * 0.80, low + stroke / 2), radius=stroke * 0.25, fill=GLYPH)

    icon = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    icon.paste(face, (0, 0), mask)
    return icon.resize((size, size), Image.LANCZOS)


images = [draw(size) for size in SIZES]
OUTPUT.parent.mkdir(exist_ok=True)
images[-1].save(OUTPUT, sizes=[(size, size) for size in SIZES], append_images=images[:-1])
