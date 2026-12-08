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
        matrix = record.get("indexToWorld")
        if not finite_vector(matrix, 16):
            raise SystemExit(f"{name}: invalid index-to-world matrix")
        if any(abs(matrix[index]) > 1e-9 for index in (3, 7, 11)) or abs(matrix[15] - 1.0) > 1e-9:
            raise SystemExit(f"{name}: matrix is not affine in ORRERY row-vector convention")
        basis = [matrix[0:3], matrix[4:7], matrix[8:11]]
        lengths = [math.sqrt(sum(component * component for component in axis)) for axis in basis]
        if any(abs(length - record["voxelSizeMeters"]) > 1e-8 for length in lengths):
            raise SystemExit(f"{name}: basis scale disagrees with voxel size")
        for left, right in ((0, 1), (0, 2), (1, 2)):
            dot = sum(basis[left][i] * basis[right][i] for i in range(3))
            if abs(dot) > 1e-8:
                raise SystemExit(f"{name}: basis contains shear")
        index_bounds = record.get("activeIndexBounds", {})
        if not finite_vector(index_bounds.get("min"), 3) or not finite_vector(index_bounds.get("max"), 3):
            raise SystemExit(f"{name}: invalid active index bounds")
        if any(index_bounds["min"][axis] > index_bounds["max"][axis] for axis in range(3)):
            raise SystemExit(f"{name}: inverted active index bounds")
        bounds = record.get("boundsWorldMeters", {})
        if not finite_vector(bounds.get("min"), 3) or not finite_vector(bounds.get("max"), 3):
            raise SystemExit(f"{name}: invalid world bounds")
        if any(bounds["min"][axis] >= bounds["max"][axis] for axis in range(3)):
            raise SystemExit(f"{name}: inverted world bounds")
        transformed = []
        for corner in range(8):
            index = [
                index_bounds["max"][axis] + 0.5 if corner & (1 << axis)
                else index_bounds["min"][axis] - 0.5
                for axis in range(3)
            ]
            transformed.append([
                sum(index[row] * matrix[row * 4 + column] for row in range(3))
                + matrix[12 + column]
                for column in range(3)
            ])
        expected_min = [min(point[axis] for point in transformed) for axis in range(3)]
        expected_max = [max(point[axis] for point in transformed) for axis in range(3)]
        for axis in range(3):
            if not math.isclose(bounds["min"][axis], expected_min[axis], rel_tol=1e-8, abs_tol=1e-8):
                raise SystemExit(f"{name}: world minimum disagrees with transformed voxel bounds")
            if not math.isclose(bounds["max"][axis], expected_max[axis], rel_tol=1e-8, abs_tol=1e-8):
                raise SystemExit(f"{name}: world maximum disagrees with transformed voxel bounds")
        if record.get("valid") is not True:
            raise SystemExit(f"{name}: native validation failed")
    print(f"verified {len(records)} normalized OpenVDB metadata records")


if __name__ == "__main__":
    main()
