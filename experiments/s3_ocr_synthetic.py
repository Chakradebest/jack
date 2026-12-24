"""Experiment S3, text reading, on pictures drawn by this program.

No screen capture: because we draw the labels, we know the right answers exactly.
Real apps are harder, so treat the scores as a best case.

A label counts as read only if its text matches AND it was found in the right place.
"""
import statistics
import time

import numpy as np
import psutil
from PIL import Image, ImageDraw, ImageFont

from ocr_engines import RapidOcr, WindowsOcr

WIDTH, HEIGHT = 2560, 1600
LABELS = """Inspector|Media Pool|Effects Library|Opacity|Blend Mode|Position|Rotation|Scale
Add Mask|Layer Style|Tracking Data|Keyframe|Composition|Timeline|Render Queue|Color Wheels
Node Editor|Qualifier|Power Window|Curves|Highlights|Shadows|Contrast|Saturation
Feather|Expansion|Track Matte|Parent|Motion Blur|Solo|Lock|Snapping|Proxy|Export
Outliner|Modifier|Subdivision|Viewport|Shading|Normals|Bevel|Extrude|Loop Cut|Origin""".replace("\n", "|").split("|")
THEMES = {
    "dark": ((40, 40, 40), (200, 200, 200)),
    "dark, dim text": ((40, 40, 40), (120, 120, 120)),
    "light": ((240, 240, 240), (30, 30, 30)),
}
SIZES = [10, 12, 14, 18, 24]   # height setting in real pixels; 18 is normal text at 150% scaling


def draw(theme, size):
    """Draw every label on a grid. Returns the picture and the true positions."""
    background, ink = THEMES[theme]
    img = Image.new("RGB", (WIDTH, HEIGHT), background)
    pen = ImageDraw.Draw(img)
    font = ImageFont.truetype("segoeui.ttf", size)
    truth = []
    for i, label in enumerate(LABELS):
        x, y = 60 + (i % 7) * 350, 80 + (i // 7) * 240
        pen.text((x, y), label, font=font, fill=ink)
        truth.append((label, pen.textbbox((x, y), label, font=font)))
    return np.array(img)[:, :, ::-1].copy(), truth


def clean(text):
    return "".join(text.lower().split())


def score(found, truth):
    """How many labels were read exactly, in the right place?"""
    right = 0
    for label, (l, t, r, b) in truth:
        inside = [f for f in found
                  if l - 8 <= (f[1] + f[3]) / 2 <= r + 8 and t - 8 <= (f[2] + f[4]) / 2 <= b + 8]
        inside.sort(key=lambda f: f[1])
        right += clean("".join(f[0] for f in inside)) == clean(label)
    return right


def main():
    engines = [WindowsOcr(), RapidOcr(2000), RapidOcr(2600)]
    warm_up, _ = draw("dark", 18)
    for engine in engines:
        engine.read(warm_up)

    print(f"{len(LABELS)} labels per picture, {WIDTH} x {HEIGHT}")
    print(f"{'theme':16}{'size':>5}  " + "".join(f"{e.name:>28}" for e in engines))
    times = {e.name: [] for e in engines}
    cpu = {e.name: 0.0 for e in engines}
    me = psutil.Process()
    for theme in THEMES:
        for size in SIZES:
            picture, truth = draw(theme, size)
            row = ""
            for engine in engines:
                used = sum(me.cpu_times()[:2])
                start = time.perf_counter()
                found = engine.read(picture)
                times[engine.name].append(time.perf_counter() - start)
                cpu[engine.name] += sum(me.cpu_times()[:2]) - used
                row += f"{score(found, truth):>28}"
            print(f"{theme:16}{size:>5}  {row}")
    for name, t in times.items():
        print(f"{name}: middle time {statistics.median(t):.2f} s, slowest {max(t):.2f} s, "
              f"processor time per picture {cpu[name] / len(t):.2f} s")


if __name__ == "__main__":
    main()
