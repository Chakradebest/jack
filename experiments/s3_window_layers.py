"""Experiment S3 on real windows: does what Jack reads match what Windows reports?

Takes one picture of each window, keeps it in memory, and prints ONLY counts.
No text from the window is printed or saved.

Usage: python s3_window_layers.py HWND [HWND ...]     (HWND = a window's number)
"""
import ctypes
import re
import sys
import time
from ctypes import wintypes

ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))  # real pixels

import uiautomation as auto  # noqa: E402  (must come after the line above)

from capture_window import capture  # noqa: E402
from ocr_engines import RapidOcr, WindowsOcr  # noqa: E402

CLICKABLE = {"ButtonControl", "CheckBoxControl", "ComboBoxControl", "EditControl", "HyperlinkControl",
             "ListItemControl", "MenuItemControl", "RadioButtonControl", "SliderControl",
             "SplitButtonControl", "TabItemControl", "TreeItemControl"}


def frame_of(hwnd):
    """The window's visible edges in real pixels."""
    r = wintypes.RECT()
    ctypes.windll.dwmapi.DwmGetWindowAttribute(
        wintypes.HWND(hwnd), 9, ctypes.byref(r), ctypes.sizeof(r))
    return r.left, r.top, r.right, r.bottom


def controls_of(hwnd, limit=4000):
    """Visible named controls: (type, name, left, top, right, bottom) relative to the window."""
    x0, y0, x1, y1 = frame_of(hwnd)
    found = []
    for control, _ in auto.WalkControl(auto.ControlFromHandle(hwnd), includeTop=False):
        if len(found) >= limit:
            break
        try:
            r = control.BoundingRectangle
            if not control.Name or control.IsOffscreen or r.width() <= 0 or r.height() <= 0:
                continue
            if r.left < x0 or r.top < y0 or r.right > x1 or r.bottom > y1:
                continue
            found.append((control.ControlTypeName, control.Name,
                          r.left - x0, r.top - y0, r.right - x0, r.bottom - y0))
        except Exception:
            continue
    return found


def clean(text):
    return re.sub(r"[^a-z0-9]", "", text.lower())


def text_inside(words, box, pad=4):
    left, top, right, bottom = box
    inside = [w for w in words if left - pad <= (w[1] + w[3]) / 2 <= right + pad
              and top - pad <= (w[2] + w[4]) / 2 <= bottom + pad]
    # Group into lines, then read left to right.
    inside.sort(key=lambda w: (round((w[2] + w[4]) / 2 / 14), w[1]))
    return clean("".join(w[0] for w in inside))


def main():
    readers = [WindowsOcr(), WindowsOcr(enlarge=2), RapidOcr(2600, threads=4)]
    for hwnd in map(int, sys.argv[1:]):
        controls = controls_of(hwnd)
        start = time.perf_counter()
        picture = capture(hwnd)
        took = time.perf_counter() - start
        x0, y0, x1, y1 = frame_of(hwnd)
        h, w = picture.shape[:2]
        print(f"\nWindow {w}x{h}, Windows says {x1 - x0}x{y1 - y0}, captured in {took:.2f} s, "
              f"black: {picture.max() == 0}")
        labels = [c for c in controls if c[0] == "TextControl" and len(clean(c[1])) > 1]
        clickable = [c for c in controls if c[0] in CLICKABLE and len(clean(c[1])) > 1]
        print(f"Named by Windows: {len(labels)} text labels, {len(clickable)} clickable controls")
        for reader in readers:
            start = time.perf_counter()
            words = reader.read(picture)
            took = time.perf_counter() - start
            exact = sum(clean(c[1]) == text_inside(words, c[2:]) for c in labels)
            shown = sum(bool(text_inside(words, c[2:])) for c in clickable)
            match = sum(clean(c[1])[:12] in text_inside(words, c[2:]) for c in clickable)
            orphans = 0
            for word in words:
                cx, cy = (word[1] + word[3]) / 2, (word[2] + word[4]) / 2
                near = any(c[2] - 4 <= cx <= c[4] + 4 and c[3] - 4 <= cy <= c[5] + 4
                           for c in labels + clickable)
                orphans += len(clean(word[0])) > 2 and not near
            print(f"  {reader.name:36} {took:5.2f} s  labels exact {exact}/{len(labels)}   "
                  f"clickable: name readable on it {match}, other text on it {shown - match}, "
                  f"no text (icon) {len(clickable) - shown}   text Windows didn't list: {orphans}")


if __name__ == "__main__":
    main()
