"""Experiments S1 and S5, first look: a see-through, click-through overlay that
follows a window. It uses a plain test window made by this program.

No screen capture, no clicks, no installs. Runs for about 10 seconds.
"""
import ctypes
import statistics
import subprocess
import sys
import time
from ctypes import wintypes

import psutil
import win32api
import win32con
import win32gui

user32 = ctypes.windll.user32
user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
TARGET = "Jack test target"

if "--target" in sys.argv:                      # the test window runs as its own program
    import tkinter
    root = tkinter.Tk()
    root.title(TARGET)
    root.geometry("700x450+300+250")
    root.after(15000, root.destroy)
    root.mainloop()
    sys.exit()


def edges(hwnd):
    r = wintypes.RECT()
    ctypes.windll.dwmapi.DwmGetWindowAttribute(wintypes.HWND(hwnd), 9, ctypes.byref(r), 16)
    return r.left, r.top, r.right, r.bottom


def paint(hwnd, msg, wparam, lparam):
    if msg == win32con.WM_PAINT:
        dc, ps = win32gui.BeginPaint(hwnd)
        box = win32gui.GetClientRect(hwnd)
        win32gui.FillRect(dc, box, win32gui.CreateSolidBrush(0))
        pen = win32gui.CreatePen(win32con.PS_SOLID, 5, win32api.RGB(150, 110, 255))
        old = win32gui.SelectObject(dc, pen)
        win32gui.SelectObject(dc, win32gui.GetStockObject(win32con.NULL_BRUSH))
        win32gui.RoundRect(dc, 3, 3, box[2] - 3, box[3] - 3, 16, 16)
        win32gui.SelectObject(dc, old)
        win32gui.DeleteObject(pen)
        win32gui.EndPaint(hwnd, ps)
        return 0
    return win32gui.DefWindowProc(hwnd, msg, wparam, lparam)


helper = subprocess.Popen([sys.executable, __file__, "--target"])
try:
    target = 0
    for _ in range(100):
        target = win32gui.FindWindow(None, TARGET)
        if target:
            break
        time.sleep(0.05)
    time.sleep(0.5)

    cls = win32gui.WNDCLASS()
    cls.lpszClassName, cls.lpfnWndProc = "JackOverlayTest", paint
    win32gui.RegisterClass(cls)
    style = (win32con.WS_EX_LAYERED | win32con.WS_EX_TRANSPARENT | win32con.WS_EX_TOPMOST |
             win32con.WS_EX_NOACTIVATE | win32con.WS_EX_TOOLWINDOW)
    overlay = win32gui.CreateWindowEx(style, "JackOverlayTest", "", win32con.WS_POPUP,
                                      0, 0, 10, 10, 0, 0, 0, None)
    win32gui.SetLayeredWindowAttributes(overlay, 0, 0, win32con.LWA_COLORKEY)

    def mark_rect():                             # a spot at a fixed place inside the target
        l, t, _, _ = edges(target)
        return l + 200, t + 150, 220, 90

    placed = None

    def follow():
        global placed
        want = mark_rect()
        if want != placed:
            win32gui.SetWindowPos(overlay, win32con.HWND_TOPMOST, *want,
                                  win32con.SWP_NOACTIVATE | win32con.SWP_SHOWWINDOW)
            placed = want
        win32gui.PumpWaitingMessages()

    before = win32gui.GetForegroundWindow()
    follow()
    print("Took keyboard focus:", win32gui.GetForegroundWindow() == overlay != before)

    x, y, w, h = mark_rect()
    under = win32gui.GetAncestor(win32gui.WindowFromPoint((x + w // 2, y + h // 2)), win32con.GA_ROOT)
    print("Mouse passes through to the app below:", under == target)
    print("Can be hidden from Jack's own captures:",
          bool(user32.SetWindowDisplayAffinity(wintypes.HWND(overlay), 0x11)))

    me, lags, worst = psutil.Process(), [], 0
    cpu, start = sum(me.cpu_times()[:2]), time.perf_counter()
    for i in range(240):                         # move the target steadily for about 4 seconds
        win32gui.SetWindowPos(target, 0, 300 + i * 3, 250 + i, 0, 0,
                              win32con.SWP_NOSIZE | win32con.SWP_NOZORDER | win32con.SWP_NOACTIVATE
                              | win32con.SWP_ASYNCWINDOWPOS)
        moved = time.perf_counter()
        while time.perf_counter() - moved < 0.016:
            changed = mark_rect() != placed
            follow()
            if changed:
                lags.append((time.perf_counter() - moved) * 1000)
            time.sleep(0.001)
        got, want = win32gui.GetWindowRect(overlay), mark_rect()
        worst = max(worst, abs(got[0] - want[0]), abs(got[1] - want[1]))
    took = time.perf_counter() - start
    print(f"Followed {len(lags)} movements: middle delay {statistics.median(lags):.1f} ms, "
          f"slowest {max(lags):.1f} ms, largest leftover error {worst} px")
    print(f"Processor use while following: {100 * (sum(me.cpu_times()[:2]) - cpu) / took:.0f}% of one core")

    began = time.perf_counter()                  # minimise: the mark must vanish
    win32gui.ShowWindow(target, win32con.SW_MINIMIZE)
    while not win32gui.IsIconic(target):
        time.sleep(0.001)
    win32gui.ShowWindow(overlay, win32con.SW_HIDE)
    print(f"Hidden after minimising: {not win32gui.IsWindowVisible(overlay)}, "
          f"{(time.perf_counter() - began) * 1000:.0f} ms")
finally:
    helper.terminate()
