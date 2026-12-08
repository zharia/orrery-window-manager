#!/usr/bin/env python3
"""Validate the compositor's one-shot 32-bit BMP framebuffer capture."""

from __future__ import annotations

import struct
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: verify-screenshot.py PATH", file=sys.stderr)
        return 2

    path = Path(sys.argv[1])
    data = path.read_bytes()
    if len(data) < 54:
        raise SystemExit(f"screenshot is truncated: {len(data)} bytes")

    signature, file_size, _reserved, pixel_offset = struct.unpack_from("<2sI4xI", data)
    dib_size, width, signed_height, planes, bits_per_pixel, compression = struct.unpack_from(
        "<IiiHHI", data, 14
    )
    if signature != b"BM":
        raise SystemExit("screenshot does not have a BMP signature")
    if dib_size != 40 or planes != 1 or bits_per_pixel != 32 or compression != 0:
        raise SystemExit("screenshot is not an uncompressed 32-bit BITMAPINFOHEADER image")
    if width <= 0 or signed_height >= 0:
        raise SystemExit("screenshot dimensions must be positive width and top-down height")
    height = -signed_height
    expected_pixels = width * height * 4
    if pixel_offset != 54 or len(data) < pixel_offset + expected_pixels:
        raise SystemExit("screenshot pixel payload is truncated")
    if file_size != len(data):
        raise SystemExit(f"BMP header size {file_size} differs from file size {len(data)}")

    print(
        f"Framebuffer screenshot verified: {path} "
        f"{width}x{height} RGBA-derived BGRA32, {len(data)} bytes"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
