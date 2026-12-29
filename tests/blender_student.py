"""Runs inside Blender as a pretend student. Start Blender with --enable-event-simulate, so
clicks are made inside Blender and the real mouse stays free.

Reads one command a line: "reset", "click X Y" (real screen pixels), "keys S Z 0 . 0 5 RET"
or "is EXPRESSION".
"""
import ctypes
import queue
import sys
import threading

import bpy

commands = queue.Queue()
waiting = []


def listen():
    for line in sys.stdin:
        commands.put(line.strip())


DIGITS = dict(zip("0123456789", ["ZERO", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE"]))


def event(kind, value, x, y, letter=None):
    more = {"unicode": letter} if letter else {}
    bpy.context.window_manager.windows[0].event_simulate(type=kind, value=value, x=x, y=y, **more)


def press(key):
    """One key, over the middle of the 3D view, where a person's mouse would be."""
    area = next(a for a in bpy.context.window_manager.windows[0].screen.areas if a.type == "VIEW_3D")
    x, y = area.x + area.width // 2, area.y + area.height // 3
    letter = key.lower() if len(key) == 1 else None
    kind = DIGITS.get(key) or {".": "PERIOD", "-": "MINUS"}.get(key) or key
    waiting.extend([("MOUSEMOVE", "NOTHING", x, y), (kind, "PRESS", x, y, letter), (kind, "RELEASE", x, y)])


def click(x, y):
    user = ctypes.windll.user32
    window = user.FindWindowW("GHOST_WindowClass", None)
    corner = (ctypes.c_long * 2)(0, 0)
    size = (ctypes.c_long * 4)()
    user.ClientToScreen(window, corner)
    user.GetClientRect(window, size)
    x, y = x - corner[0], size[3] - (y - corner[1])
    # One at a time, as a person would: Blender has to see the pointer arrive first.
    waiting.extend([("MOUSEMOVE", "NOTHING", x - 3, y), ("MOUSEMOVE", "NOTHING", x, y), None,
                    ("LEFTMOUSE", "PRESS", x, y), ("LEFTMOUSE", "RELEASE", x, y)])


def tick():
    if waiting:
        now = waiting.pop(0)
        if now:
            event(*now)
        return 0.06
    try:
        command, _, rest = commands.get_nowait().partition(" ")
    except queue.Empty:
        return 0.05
    if command == "reset":
        bpy.ops.wm.read_homefile(use_factory_startup=True)
        bpy.context.preferences.view.show_splash = False
        print("DONE", flush=True)
    elif command == "click":
        click(*map(int, rest.split()))
    elif command == "keys":
        for key in rest.split():
            press(key)
    elif command == "is":
        area = next(a for a in bpy.context.window_manager.windows[0].screen.areas if a.type == "VIEW_3D")
        names = {"D": bpy.data, "C": bpy.context, "O": bpy.context.view_layer.objects, "view": area.spaces[0].region_3d}
        print("IS", bool(eval(rest, names)), flush=True)
    elif command == "say":
        print("IS", eval(rest, {"D": bpy.data, "O": bpy.context.view_layer.objects, "W": bpy.context.window_manager}), flush=True)
    return 0.05


bpy.context.preferences.view.show_splash = False
threading.Thread(target=listen, daemon=True).start()
bpy.app.timers.register(tick, persistent=True)
print("DONE", flush=True)
