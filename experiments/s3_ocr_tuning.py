"""Experiment S3, text reading: can we get speed AND small-text accuracy?

Same computer-drawn pictures as s3_ocr_synthetic.py. No screen capture.
"""
import statistics
import time

import psutil

from ocr_engines import RapidOcr, WindowsOcr
from s3_ocr_synthetic import LABELS, THEMES, draw, score

print("Windows OCR largest picture side:", WindowsOcr.max_side())
me = psutil.Process()


def measure(engine, crop=None):
    """crop = (width, height): read only that top-left part, like one panel."""
    engine.read(draw("dark", 18)[0][:400, :800])
    scores, times, cpu = [], [], []
    for theme in THEMES:
        for size in (10, 12, 14):
            picture, truth = draw(theme, size)
            if crop:
                picture = picture[:crop[1], :crop[0]].copy()
                truth = [t for t in truth if t[1][2] < crop[0] and t[1][3] < crop[1]]
            used, start = sum(me.cpu_times()[:2]), time.perf_counter()
            found = engine.read(picture)
            times.append(time.perf_counter() - start)
            cpu.append(sum(me.cpu_times()[:2]) - used)
            scores.append(f"{score(found, truth)}/{len(truth)}")
    area = f"panel {crop[0]}x{crop[1]}" if crop else "full screen"
    print(f"{engine.name:40}{area:16}{statistics.median(times):6.2f} s"
          f"{statistics.median(cpu):8.2f} cpu-s   " + " ".join(scores), flush=True)


print("Scores: sizes 10, 12, 14 for each theme in turn:", ", ".join(THEMES))
measure(WindowsOcr())
measure(WindowsOcr(enlarge=2))
measure(WindowsOcr(enlarge=3))
measure(RapidOcr(2600, threads=4))
measure(RapidOcr(2600, threads=4), crop=(800, 1000))
