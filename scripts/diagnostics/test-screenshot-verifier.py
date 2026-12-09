#!/usr/bin/env python3
"""Exercise screenshot verification for visible and blank framebuffer captures."""

from __future__ import annotations

import struct
import subprocess
import sys
import tempfile
from pathlib import Path


def write_bmp(path: Path, pixels: bytes, width: int, height: int) -> None:
    image_bytes = width * height * 4
    header = (
        b"BM"
        + struct.pack("<I", 54 + image_bytes)
        + bytes(4)
        + struct.pack("<I", 54)
        + struct.pack(
            "<IiiHHIIiiII",
            40,
            width,
            -height,
            1,
            32,
            0,
            image_bytes,
            2835,
            2835,
            0,
            0,
        )
    )
    path.write_bytes(header + pixels)


def main() -> int:
    verifier = Path(__file__).with_name("verify-screenshot.py")
    with tempfile.TemporaryDirectory(prefix="orrery-screenshot-test-") as directory:
        root = Path(directory)
        blank = root / "blank.bmp"
        write_bmp(blank, bytes((0, 0, 0, 255)) * (32 * 32), 32, 32)
        rejected = subprocess.run(
            [sys.executable, str(verifier), str(blank)],
            capture_output=True,
            text=True,
            check=False,
        )
        if rejected.returncode == 0 or "insufficient visible client content" not in rejected.stderr:
            raise SystemExit("blank framebuffer was incorrectly accepted")

        visible = root / "visible.bmp"
        pixels = bytearray(bytes((0, 0, 0, 255)) * (32 * 32))
        for offset in range(0, 300 * 4, 4):
            pixels[offset : offset + 4] = bytes((255, 255, 255, 255))
        write_bmp(visible, bytes(pixels), 32, 32)
        subprocess.run([sys.executable, str(verifier), str(visible)], check=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
