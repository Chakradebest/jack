"""Take ONE picture of ONE window and keep it in memory.

Safety:
  * It asks you to type "yes" every time, naming the window it will look at.
  * It captures a single window, never the whole screen.
  * It saves nothing unless you add --save. Saved pictures go only to
    experiments/captures, which Git ignores.

Example:  python capture_window.py "Settings"
"""
import argparse
import datetime
import pathlib
import threading

import win32gui


def find_windows(title_part):
    """Visible windows whose title contains the given text."""
    found = []

    def check(hwnd, _):
        title = win32gui.GetWindowText(hwnd)
        if win32gui.IsWindowVisible(hwnd) and title_part.lower() in title.lower():
            found.append((hwnd, title))
        return True

    win32gui.EnumWindows(check, None)
    return found


def capture(hwnd, wait_seconds=5):
    """Return one picture of the window as rows x columns x blue/green/red."""
    from windows_capture import WindowsCapture
    session = WindowsCapture(cursor_capture=False, window_hwnd=hwnd)
    result, done = {}, threading.Event()

    @session.event
    def on_frame_arrived(frame, control):
        if "picture" not in result:
            result["picture"] = frame.frame_buffer[:, :, :3].copy()
        control.stop()
        done.set()

    @session.event
    def on_closed():
        done.set()

    control = session.start_free_threaded()
    done.wait(wait_seconds)
    control.stop()
    if "picture" not in result:
        raise RuntimeError("No picture arrived. The window may be minimised or protected.")
    return result["picture"]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("title", help="part of the window's title")
    parser.add_argument("--save", action="store_true", help="also save it for marking answers")
    args = parser.parse_args()

    windows = find_windows(args.title)
    if len(windows) != 1:
        print(f"{len(windows)} windows match. Use a title that matches exactly one.")
        return
    hwnd, title = windows[0]
    action = "capture AND SAVE" if args.save else "capture (not saved)"
    if input(f'About to {action}: "{title}". Type yes to allow: ').strip().lower() != "yes":
        print("Cancelled. Nothing was captured.")
        return

    picture = capture(hwnd)
    h, w = picture.shape[:2]
    print(f"Captured {w} x {h}. Completely black: {picture.max() == 0}")
    if args.save:
        import cv2
        folder = pathlib.Path(__file__).parent / "captures"
        folder.mkdir(exist_ok=True)
        path = folder / f"{datetime.datetime.now():%Y%m%d-%H%M%S}.png"
        cv2.imwrite(str(path), picture)
        print("Saved to", path)


if __name__ == "__main__":
    main()
