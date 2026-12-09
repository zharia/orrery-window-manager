#!/usr/bin/env python3
"""Validate the compositor's top-down 32-bit BMP capture and visible content."""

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

    signature, file_size, pixel_offset = struct.unpack_from("<2sI4xI", data)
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
    pixel_count = width * height
    expected_pixels = pixel_count * 4
    if pixel_offset != 54 or len(data) != pixel_offset + expected_pixels:
        raise SystemExit("screenshot pixel payload is truncated or has unexpected trailing data")
    if file_size != len(data):
        raise SystemExit(f"BMP header size {file_size} differs from file size {len(data)}")

    pixels = memoryview(data)[pixel_offset:]
    visible_pixels = sum(
        1
        for offset in range(0, expected_pixels, 4)
        if max(pixels[offset], pixels[offset + 1], pixels[offset + 2]) >= 160
    )
    minimum_visible_pixels = max(256, pixel_count // 500)
    if visible_pixels < minimum_visible_pixels:
        raise SystemExit(
            "screenshot contains insufficient visible client content: "
            f"{visible_pixels} bright pixels; expected at least {minimum_visible_pixels}"
        )

    print(
        f"Framebuffer screenshot verified: {path} "
        f"{width}x{height} BGRA32, {visible_pixels} visible pixels, {len(data)} bytes"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
