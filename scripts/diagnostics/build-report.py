#!/usr/bin/env python3
"""Build a privacy-preserving, machine-readable ORRERY session summary."""

import json
import re
import sys
from pathlib import Path


def parse_metrics(raw: str) -> dict[str, object]:
    metrics: dict[str, object] = {}
    for key, value in re.findall(r"([A-Za-z_][A-Za-z0-9_]*)=([^ ]+)", raw):
        if value.isdigit():
            metrics[key] = int(value)
        else:
            try:
                metrics[key] = float(value.removesuffix("ms"))
                if value.endswith("ms"):
                    metrics[f"{key}_unit"] = "ms"
            except ValueError:
                metrics[key] = value
    return metrics


def main() -> int:
    if len(sys.argv) != 6:
        print(
            "usage: build-report.py LOG OUTPUT COMMIT EXIT_STATUS UTC_STAMP",
            file=sys.stderr,
        )
        return 2

    log_path, output_path, commit, exit_status, stamp = sys.argv[1:]
    log_file = Path(log_path)
    text = log_file.read_text(errors="replace")
    summary: list[str] = []
    phases: list[str] = []

    for line in text.splitlines():
        if "DIAGNOSTIC_PHASE " in line:
            phases.append(line.split("DIAGNOSTIC_PHASE ", 1)[1].strip())
        if any(
            token in line
            for token in (
                "aggregate:",
                "latency:",
                "Graphics inventory:",
                "DRM inventory:",
                "KMS inventory:",
                "Compositor lifecycle:",
                "Kitty diagnostic client:",
                "monitor stopped:",
            )
        ):
            summary.append(line.strip())

    aggregates: dict[str, dict[str, object]] = {}
    for line in summary:
        label, separator, raw = line.partition(":")
        if separator:
            aggregates[label.strip()] = {
                "raw": raw.strip(),
                "metrics": parse_metrics(raw),
            }

    report = {
        "schema_version": 1,
        "session": {
            "stamp_utc": stamp,
            "commit": commit,
            "exit_status": int(exit_status),
        },
        "phase_markers": phases,
        "aggregates": aggregates,
        "summary_lines": summary,
        "log": {
            "filename": log_file.name,
            "bytes": log_file.stat().st_size,
        },
    }
    Path(output_path).write_text(
        json.dumps(report, indent=2, sort_keys=True) + "\n"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
