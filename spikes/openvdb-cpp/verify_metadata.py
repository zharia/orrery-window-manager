#!/usr/bin/env python3
"""Validate normalized metadata JSON emitted by the OpenVDB evaluation probe."""
import json
import math
import pathlib
import sys

EXPECTED = {
    "density": ("density", "fog-volume"),
    "smoke_density": ("density", "fog-volume"),
    "fog_density": ("density", "fog-volume"),
    "smoke_level_set": ("level-set", "level-set"),
}


def finite_vector(value, length):
    return (
        isinstance(value, list)
        and len(value) == length
        and all(isinstance(item, (int, float)) and math.isfinite(item) for item in value)
    )


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: verify_metadata.py OUTPUT_LOG")
    records = []
    for line in pathlib.Path(sys.argv[1]).read_text(encoding="utf-8").splitlines():
        if '"record":"openvdb_grid_metadata"' in line:
            records.append(json.loads(line))
    if len(records) != len(EXPECTED):
        raise SystemExit(f"expected {len(EXPECTED)} metadata records, found {len(records)}")
    seen = set()
    for record in records:
        name = record.get("gridName")
        if name not in EXPECTED or name in seen:
            raise SystemExit(f"unexpected or duplicate grid name: {name!r}")
        seen.add(name)
        semantic, grid_class = EXPECTED[name]
        if record.get("record") != "openvdb_grid_metadata" or record.get("schemaVersion") != 1:
            raise SystemExit(f"{name}: invalid record discriminator")
        if record.get("fieldType") != "float" or record.get("semantic") != semantic:
            raise SystemExit(f"{name}: field type or semantic mismatch")
        if record.get("gridClass") != grid_class:
            raise SystemExit(f"{name}: grid class mismatch: {record.get('gridClass')!r}")
        if record.get("gridCount") != len(EXPECTED) or record.get("activeVoxelCount", 0) <= 0:
            raise SystemExit(f"{name}: invalid grid or active voxel count")
        if not math.isfinite(record.get("voxelSizeMeters", float("nan"))) or record["voxelSizeMeters"] <= 0:
            raise SystemExit(f"{name}: invalid voxel size")
        if not finite_vector(record.get("indexToWorld"), 16):
            raise SystemExit(f"{name}: invalid index-to-world matrix")
        bounds = record.get("boundsWorldMeters", {})
        if not finite_vector(bounds.get("min"), 3) or not finite_vector(bounds.get("max"), 3):
            raise SystemExit(f"{name}: invalid world bounds")
        if any(bounds["min"][axis] > bounds["max"][axis] for axis in range(3)):
            raise SystemExit(f"{name}: inverted world bounds")
        if record.get("valid") is not True:
            raise SystemExit(f"{name}: native validation failed")
    print(f"verified {len(records)} normalized OpenVDB metadata records")


if __name__ == "__main__":
    main()
