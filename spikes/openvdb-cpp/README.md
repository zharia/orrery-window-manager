# OpenVDB evaluation spike

This is an optional, isolated C++ evaluation harness. It is not a production ORRERY dependency and does not place OpenVDB in the compositor's hot path.

## What it evaluates

- OpenVDB `PointIndexGrid` build and radial query against the same linear point array, with hit-count parity enforced.
- Index voxel size and active topology metrics.
- Sparse density and level-set grid creation.
- VDB file save/reopen and a world-grid sample sanity check.

The point-index workload is deliberately points/landmarks. It does not claim that PointIndexGrid is an AABB BVH or that a sparse voxel occupancy grid is the best discrete-object broad phase. Compare results with the compositor's linear and median-split BVH benchmarks, and include build/update cost and memory.

## Build and run

On Linux with the OpenVDB development package installed:

```sh
cmake -S spikes/openvdb-cpp -B build/openvdb-evaluation -DCMAKE_BUILD_TYPE=Release
cmake --build build/openvdb-evaluation --parallel
./build/openvdb-evaluation/orrery_openvdb_evaluation 100000
```

The executable accepts 1 to 5,000,000 deterministic points. It writes its temporary VDB file to the system temporary directory and removes it after round-trip validation.

## Interpretation

A faster point range query does not by itself justify OpenVDB for Window bounds. OpenVDB is a strong candidate for sparse point and volume workloads; BVH/R-tree remain the more natural candidates for object AABB broad phase. This harness is an initial API/feasibility benchmark; production selection still requires representative ORRERY distributions, p50/p95/p99, update/invalidation cost, memory and target-hardware runs.

The radial reference uses an **open radius** (`distance < radius`), matching OpenVDB's radial iterator semantics. Points exactly on the radius boundary are excluded; the deterministic test includes four boundary points so this convention is explicit.

## First verified CI result (OpenVDB 10.0.1, Ubuntu 24.04)

At 10,000 deterministic points and 1 m voxels, the successful run reported:

- Point-index build: **2.10 ms**
- Linear radial query: **8.63 µs**
- OpenVDB radial query: **9.35 µs**
- Hit parity: **109 / 109** (strictly inside the radius; boundary points excluded)

Thus PointIndexGrid did **not** beat the linear query at 10k in this workload, before amortising its build cost. It is not a candidate replacement for the compositor's AABB index on this size/distribution.

The same run round-tripped a density grid (2,109 active voxels) and a level set (4,982 active voxels). A 96×96 CPU raymarch prototype, clipped by a synthetic opaque depth plane at z=0, completed in **22.53 ms**, with 5,016 visible pixels. This validates sparse field sampling and basic front-to-back Beer–Lambert integration only; it is not the production wgpu renderer and has no ORRERY output integration.

The CI workflow now repeats the point benchmark at 100,000 points to measure the query/build crossover rather than extrapolating from 10k.
