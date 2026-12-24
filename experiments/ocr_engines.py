"""Two text readers behind one simple function each.

Both take a picture (a NumPy array: rows x columns x blue/green/red) and return
a list of (text, left, top, right, bottom) in real pixels. Both run offline.
"""
import asyncio

import numpy as np


class WindowsOcr:
    """The text reader built into Windows."""

    def __init__(self, enlarge=1):
        # Enlarging the picture first helps with small text.
        from winrt.windows.media.ocr import OcrEngine
        self.enlarge = enlarge
        self.name = "Windows OCR" + (f", {enlarge}x larger" if enlarge > 1 else "")
        self.engine = OcrEngine.try_create_from_user_profile_languages()
        if self.engine is None:
            raise RuntimeError("Windows has no OCR language installed")

    def read(self, bgr):
        k = self.enlarge
        if k > 1:
            import cv2
            bgr = cv2.resize(bgr, None, fx=k, fy=k, interpolation=cv2.INTER_CUBIC)
        limit = self.max_side()
        if max(bgr.shape[:2]) > limit:
            raise ValueError(f"Picture is larger than Windows OCR allows ({limit})")
        return [(t, *(v / k for v in box)) for t, *box in asyncio.run(self._read(bgr))]

    @staticmethod
    def max_side():
        from winrt.windows.media.ocr import OcrEngine
        return OcrEngine.max_image_dimension

    async def _read(self, bgr):
        from winrt.windows.graphics.imaging import BitmapPixelFormat, SoftwareBitmap
        from winrt.windows.storage.streams import DataWriter
        h, w = bgr.shape[:2]
        # Windows wants a fourth value per pixel (opacity), so add one.
        bgra = np.dstack([bgr, np.full((h, w), 255, np.uint8)])
        writer = DataWriter()
        writer.write_bytes(bgra.tobytes())
        bitmap = SoftwareBitmap.create_copy_from_buffer(
            writer.detach_buffer(), BitmapPixelFormat.BGRA8, w, h)
        result = await self.engine.recognize_async(bitmap)
        found = []
        for line in result.lines:
            for word in line.words:
                r = word.bounding_rect
                found.append((word.text, r.x, r.y, r.x + r.width, r.y + r.height))
        return found


class RapidOcr:
    """An open-source text reader, running on the CPU."""

    def __init__(self, max_side=2000, threads=-1):
        from rapidocr import RapidOCR
        # Pictures wider than max_side are shrunk first, which hurts small text.
        self.name = f"RapidOCR (max side {max_side}{'' if threads < 0 else f', {threads} threads'})"
        self.engine = RapidOCR(params={"Global.max_side_len": max_side,
                                       "Global.log_level": "error",
                                       # -1 = use every core, which would slow other apps
                                       "EngineConfig.onnxruntime.intra_op_num_threads": threads,
                                       "EngineConfig.onnxruntime.inter_op_num_threads": 1 if threads > 0 else -1})

    def read(self, bgr):
        out = self.engine(bgr)
        if out.boxes is None:
            return []
        return [(t, b[:, 0].min(), b[:, 1].min(), b[:, 0].max(), b[:, 1].max())
                for t, b in zip(out.txts, out.boxes)]
