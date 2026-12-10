#!/usr/bin/env python3
"""Human-readable status view for the ORRERY OpenCode bridge ledger."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any


def load_state(path: Path) -> dict[str, Any] | None:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
        return value if isinstance(value, dict) else None
    except (OSError, json.JSONDecodeError):
        return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("state_dir", type=Path)
    parser.add_argument("task_id", nargs="?")
    args = parser.parse_args()

    task_root = args.state_dir / "tasks"
    paths = [task_root / args.task_id / "state.json"] if args.task_id else sorted(task_root.glob("*/state.json"))
    rows = [state for path in paths if (state := load_state(path)) is not None]
    rows.sort(key=lambda row: row.get("updated_at", row.get("created_at", "")), reverse=True)

    if not rows:
        print("No tracked OpenCode tasks.")
        return 0

    columns = [
        ("TASK", "task_id"),
        ("STATUS", "status"),
        ("SESSION", "session_id"),
        ("ISSUE", "issue"),
        ("QUEUE", "queue_sha"),
        ("UPDATED", "updated_at"),
    ]
    widths = {
        key: max(len(label), *(len(str(row.get(key) or "—")) for row in rows))
        for label, key in columns
    }
    print("  ".join(label.ljust(widths[key]) for label, key in columns))
    print("  ".join("-" * widths[key] for _, key in columns))
    for row in rows:
        values = []
        for label, key in columns:
            value = str(row.get(key) or "—")
            if key == "queue_sha" and value != "—":
                value = value[:10]
            if key == "updated_at" and value != "—":
                value = value.replace("T", " ").replace("+00:00", "Z")
            values.append(value.ljust(widths[key]))
        print("  ".join(values))

    print(f"\nDetailed state: {task_root}/<TASK-ID>/state.json")
    print(f"Local transcripts: {args.state_dir}/logs/<TASK-ID>.log")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
