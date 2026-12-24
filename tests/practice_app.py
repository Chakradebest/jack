"""A pretend video editor for testing Jack's teaching cursor.

Everything is drawn on one canvas, so Windows reports NO buttons: the hardest
case, like some creative apps. It really works, so a lesson can be completed:
Effects > Titles > Cinematic > Add. It writes each click to standard output.
"""
import ctypes
import sys
import threading
import tkinter as tk

if sys.platform == "win32":
    ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
root = tk.Tk()
root.title("Practice Editor")
root.geometry("1500x900+200+120")
c = tk.Canvas(root, bg="#202023", highlightthickness=0)
c.pack(fill="both", expand=True)
state = {"panel": "Media", "group": "", "pick": "", "added": False}
PANELS = ["Media", "Effects", "Transitions", "Sound"]
GROUPS = {"Effects": ["Titles", "Generators", "Filters"], "Transitions": ["Dissolve", "Wipe"],
          "Media": ["Clip 1", "Clip 2"], "Sound": ["Music", "Voice"]}
TITLES = ["Basic", "Cinematic", "Lower Third"]


def button(name, x, y, w, h, on=False, enabled=True):
    tag = f"b{x}_{y}"
    c.create_rectangle(x, y, x + w, y + h, fill="#4a4a55" if on else "#34343a", outline="#55555d", tags=tag)
    c.create_text(x + w / 2, y + h / 2, text=name, fill="#dddddd" if enabled else "#77777d",
                  font=("Segoe UI", -18), tags=tag)
    c.tag_bind(tag, "<Button-1>", lambda _: press(name) if enabled else None)


def press(name):
    print("clicked", name, flush=True)
    if name in PANELS:
        state.update(panel=name, group="", pick="")
    elif name in sum(GROUPS.values(), []):
        state.update(group=name, pick="")
    elif name in TITLES:
        state["pick"] = name
    elif name == "Add to timeline":
        state["added"] = True
        print("goal reached", flush=True)
    draw()


def draw():
    c.delete("all")
    for i, p in enumerate(PANELS):
        button(p, 20 + i * 150, 14, 140, 36, state["panel"] == p)
    c.create_text(20, 80, text=state["panel"], anchor="w", fill="#ffffff", font=("Segoe UI", -20, "bold"))
    for i, g in enumerate(GROUPS[state["panel"]]):
        button(g, 20, 110 + i * 46, 180, 38, state["group"] == g)
    if state["group"] == "Titles":
        for i, t in enumerate(TITLES):
            button(t, 230, 110 + i * 46, 180, 38, state["pick"] == t)
        button("Add to timeline", 230, 270, 180, 38, enabled=bool(state["pick"]))
    c.create_rectangle(520, 80, 1470, 560, fill="#3a5a70", outline="")
    if state["added"]:
        c.create_text(995, 320, text="CINEMATIC TITLE", fill="white", font=("Segoe UI", -64, "bold"))
    c.create_rectangle(0, 600, 1500, 900, fill="#28282c", outline="")
    c.create_text(20, 630, text="Timeline", anchor="w", fill="#dddddd", font=("Segoe UI", -18))
    c.create_rectangle(120, 740, 900, 820, fill="#3f6fa8", outline="")
    c.create_text(140, 780, text="Clip 1", anchor="w", fill="white", font=("Segoe UI", -16))
    if state["added"]:
        c.create_rectangle(300, 660, 620, 730, fill="#8a5fc0", outline="")
        c.create_text(320, 695, text="Cinematic title", anchor="w", fill="white", font=("Segoe UI", -16))


def student():
    """Each input line "x y" is a pretend click at that place on the screen."""
    for line in sys.stdin:
        x, y = map(int, line.split())
        root.after(0, lambda x=x, y=y: c.event_generate(
            "<Button-1>", x=x - c.winfo_rootx(), y=y - c.winfo_rooty()))
    root.after(0, root.destroy)


draw()
threading.Thread(target=student, daemon=True).start()
root.mainloop()
