"""Target-host benchmark for the evaluation-only OpenUSD stage adapter."""
from __future__ import annotations

import argparse
import importlib.metadata
import json
import resource
import tempfile
import time
from pathlib import Path

from stage import OpenUsdStage


def timed(action):
    started = time.perf_counter()
    value = action()
    return value, time.perf_counter() - started


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--windows", type=int, default=1000)
    parser.add_argument("--workspaces", type=int, default=8)
    args = parser.parse_args()
    if args.windows < 1 or args.workspaces < 1:
        parser.error("--windows and --workspaces must be positive")

    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory) / "benchmark.usda"
        scene, startup_seconds = timed(lambda: OpenUsdStage.create(root, "benchmark-scene"))

        _, workspace_seconds = timed(lambda: [
            scene.define_workspace(f"workspace-{index}", f"presentation-workspace-{index}")
            for index in range(args.workspaces)
        ])

        def author_windows():
            for index in range(args.windows):
                workspace_id = f"workspace-{index % args.workspaces}"
                scene.define_window(
                    f"window-{index}",
                    workspace_id,
                    f"presentation-window-{index}",
                    f"surface-binding-{index}",
                    f"context-{index % 16}",
                )

        _, window_authoring_seconds = timed(author_windows)
        prim_count, traversal_seconds = timed(lambda: sum(1 for _ in scene.stage.Traverse()))

        def resolve_identities():
            for index in range(args.windows):
                if scene.find_by_presentation_id(f"presentation-window-{index}") is None:
                    raise RuntimeError(f"identity lookup failed for window {index}")

        _, identity_lookup_seconds = timed(resolve_identities)

        def author_overrides():
            for index in range(min(args.windows, 100)):
                scene.set_transform(
                    f"presentation-window-{index}",
                    (
                        1, 0, 0, 0,
                        0, 1, 0, 0,
                        0, 0, 1, 0,
                        float(index), 0, 0, 1,
                    ),
                    layer="user",
                )

        _, override_seconds = timed(author_overrides)
        _, save_seconds = timed(scene.save)

        report = {
            "openusd_python_package": importlib.metadata.version("usd-core"),
            "windows": args.windows,
            "workspaces": args.workspaces,
            "composed_prim_count": prim_count,
            "seconds": {
                "stage_startup_and_initial_composition": startup_seconds,
                "workspace_authoring": workspace_seconds,
                "window_projection_authoring": window_authoring_seconds,
                "stage_traversal": traversal_seconds,
                "stable_identity_lookup_all_windows": identity_lookup_seconds,
                "user_override_edits_up_to_100": override_seconds,
                "durable_layer_save": save_seconds,
            },
            # Linux ru_maxrss is reported in KiB.
            "peak_process_rss_kib": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
        }
        print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
