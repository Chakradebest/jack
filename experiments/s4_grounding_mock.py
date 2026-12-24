"""Experiment S4, first look: can a local model find controls by sight, and
refuse when they aren't there?

Uses a drawn mock-up of an editing app, so every true position is known.
No screen capture. Real apps are harder: treat the result as a best case.

Usage: python s4_grounding_mock.py MODEL
"""
import base64
import io
import json
import statistics
import sys
import time
import urllib.request

from PIL import Image, ImageDraw, ImageFont

W, H = 2560, 1600


def build():
    """Draw the mock app. Returns the picture and {name: (left, top, right, bottom)}."""
    img = Image.new("RGB", (W, H), (32, 32, 35))
    d = ImageDraw.Draw(img)
    f = lambda s: ImageFont.truetype("segoeui.ttf", s)  # noqa: E731
    where = {}

    def button(name, label, x, y, w, h, size=18):
        d.rounded_rectangle((x, y, x + w, y + h), 5, fill=(58, 58, 63), outline=(80, 80, 86))
        d.text((x + w / 2, y + h / 2), label, font=f(size), fill=(205, 205, 205), anchor="mm")
        where[name] = (x, y, x + w, y + h)

    for i, name in enumerate(["File", "Edit", "Trim", "Timeline", "Clip", "Mark", "View", "Help"]):
        d.text((24 + i * 100, 12), name, font=f(18), fill=(200, 200, 200))
        where[f"the {name} menu"] = (14 + i * 100, 4, 104 + i * 100, 42)

    # Media pool on the left
    d.rectangle((0, 50, 560, 900), fill=(40, 40, 44))
    d.text((20, 62), "Media Pool", font=f(20), fill=(220, 220, 220))
    button("the Import Media button", "Import Media", 380, 58, 160, 34)
    for i in range(6):
        x, y = 24 + (i % 3) * 178, 120 + (i // 3) * 180
        d.rectangle((x, y, x + 160, y + 100), fill=(70 + i * 15, 90, 120))
        d.text((x + 80, y + 118), f"Clip {i + 1}", font=f(16), fill=(180, 180, 180), anchor="mm")
        where[f"the thumbnail of Clip {i + 1}"] = (x, y, x + 160, y + 130)

    # Viewer in the middle, with symbols that have no text
    d.rectangle((570, 50, 1880, 900), fill=(24, 24, 26))
    d.rectangle((640, 90, 1810, 800), fill=(60, 85, 105))
    d.polygon([(1212, 836), (1212, 872), (1244, 854)], fill=(210, 210, 210))
    where["the play button"] = (1200, 828, 1254, 880)
    d.rectangle((1140, 840, 1168, 868), fill=(210, 210, 210))
    where["the stop playback button"] = (1128, 828, 1180, 880)

    # Inspector on the right: the same words repeat, so the section matters
    d.rectangle((1890, 50, W, 900), fill=(40, 40, 44))
    d.text((1910, 62), "Inspector", font=f(20), fill=(220, 220, 220))
    for s, section in enumerate(["Transform", "Cropping", "Composite"]):
        top = 120 + s * 250
        d.text((1910, top), section, font=f(18), fill=(230, 230, 230))
        button(f"the Reset button in the {section} section", "Reset", 2440, top - 4, 90, 30, 15)
        for r, row in enumerate([["Zoom", "Rotation"], ["Left", "Softness"], ["Opacity", "Mode"]][s]):
            y = top + 50 + r * 60
            d.text((1930, y), row, font=f(16), fill=(175, 175, 175))
            d.line((2100, y + 12, 2400, y + 12), fill=(95, 95, 100), width=4)
            d.ellipse((2240, y + 3, 2258, y + 21), fill=(200, 200, 200))
            where[f"the {row} slider"] = (2090, y - 6, 2410, y + 30)

    # Timeline
    d.rectangle((0, 910, W, H), fill=(36, 36, 39))
    for i, tool in enumerate(["Select", "Blade", "Snap", "Link"]):
        button(f"the {tool} tool", tool, 30 + i * 100, 922, 90, 32, 15)
    for t, track in enumerate(["V2", "V1", "A1", "A2"]):
        y = 1000 + t * 130
        d.text((40, y + 40), track, font=f(18), fill=(190, 190, 190))
        button(f"the lock button on track {track}", "L", 110, y + 38, 34, 34, 15)
        d.rectangle((300 + t * 120, y, 1300 + t * 200, y + 110), fill=(60, 95 + t * 20, 150))
    return img, where


TARGETS = ["the Timeline menu", "the Import Media button", "the thumbnail of Clip 5", "the play button",
           "the stop playback button", "the Reset button in the Transform section",
           "the Reset button in the Cropping section", "the Reset button in the Composite section",
           "the Rotation slider", "the Opacity slider", "the Softness slider", "the Select tool",
           "the Blade tool", "the Link tool", "the lock button on track V2",
           "the lock button on track A1", "the Clip menu", "the Zoom slider", "the thumbnail of Clip 2",
           "the Snap tool"]
TRICKS = ["the Export button", "the Color Wheels panel", "the Fusion menu", "the Blur slider",
          "the lock button on track V3", "the record button", "the thumbnail of Clip 9",
          "the Reset button in the Stabilization section"]

PROMPT = """This is a screenshot of an editing app. Find: {t}.
If that exact control is not visible, reply {{"found": false}}.
If it is visible, reply {{"found": true, "x": X, "y": Y}} with its centre, where X and Y are \
numbers from 0 to 1000 measured from the left and top of the picture.
Reply with that JSON only."""


def ask(model, picture, target):
    body = {"model": model, "stream": False, "think": False, "format": "json", "keep_alive": "5m",
            "options": {"temperature": 0, "num_ctx": 8192, "num_predict": 60},
            "messages": [{"role": "user", "content": PROMPT.format(t=target), "images": [picture]}]}
    req = urllib.request.Request("http://127.0.0.1:11434/api/chat", json.dumps(body).encode(),
                                 {"Content-Type": "application/json"})
    reply = json.load(urllib.request.urlopen(req, timeout=300))["message"]["content"]
    try:
        r = json.loads(reply)
        return (float(r["x"]) / 1000 * W, float(r["y"]) / 1000 * H) if r.get("found") else None
    except (ValueError, KeyError, TypeError):
        return "unreadable"


def main():
    model = sys.argv[1]
    img, where = build()
    buffer = io.BytesIO()
    img.save(buffer, "PNG")
    picture = base64.b64encode(buffer.getvalue()).decode()

    start = time.perf_counter()
    ask(model, picture, "the View menu")
    print(f"{model}: first answer, including loading: {time.perf_counter() - start:.1f} s")

    n = dict.fromkeys(["correct", "wrong control", "missed the control", "declined",
                       "refused correctly", "marked something absent", "unreadable"], 0)
    times = []
    for target in TARGETS + TRICKS:
        start = time.perf_counter()
        got = ask(model, picture, target)
        times.append(time.perf_counter() - start)
        real = where.get(target)
        inside = [k for k, (l, t, r, b) in where.items()
                  if isinstance(got, tuple) and l <= got[0] <= r and t <= got[1] <= b]
        if got == "unreadable":
            result = "unreadable"
        elif real is None:
            result = "refused correctly" if got is None else "marked something absent"
        elif got is None:
            result = "declined"
        elif target in inside:
            result = "correct"
        else:                       # on another control, or on empty space?
            result = "wrong control" if inside else "missed the control"
        n[result] += 1
        if result not in ("correct", "refused correctly"):
            print(f"  {result}: {target}")
    marks = n["correct"] + n["wrong control"] + n["missed the control"] + n["marked something absent"]
    print(json.dumps(n))
    print(f"Accuracy: {n['correct']} of {marks} marks. Coverage: {n['correct']} of {len(TARGETS)} controls. "
          f"Trick questions refused: {n['refused correctly']} of {len(TRICKS)}.")
    print(f"Middle time {statistics.median(times):.2f} s, slowest {max(times):.2f} s")


if __name__ == "__main__":
    main()
