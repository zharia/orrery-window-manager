#!/usr/bin/env python3
"""Exercise the BMP verifier with a generated 1x1 top-down screenshot."""

from __future__ import annotations

import struct
import subprocess
import sys
import tempfile
from pathlib import Path


def main() -> int:
    verifier = Path(__file__).with_name("verify-screenshot.py")
    with tempfile.TemporaryDirectory(prefix="orrery-screenshot-test-") as directory:
        image = Path(directory) / "fixture.bmp"
        pixels = bytes((0, 0, 0, 255))
        header = (
            b"BM"
            + struct.pack("<I", 58)
            + bytes(4)
            + struct.pack("<I", 54)
            + struct.pack("<IiiHHIIiiII", 40, 1, -1, 1, 32, 0, 4, 2835, 2835, 0, 0)
        )
        image.write_bytes(header + pixels)
        subprocess.run([sys.executable, str(verifier), str(image)], check=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
