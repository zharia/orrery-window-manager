#!/usr/bin/env python3
"""Focused unit tests for the ORRERY OpenCode bridge runner."""
from __future__ import annotations

import importlib.util
import tempfile
import unittest
from pathlib import Path

MODULE_PATH = Path(__file__).with_name("bridge-runner.py")
SPEC = importlib.util.spec_from_file_location("orrery_bridge_runner", MODULE_PATH)
assert SPEC and SPEC.loader
runner = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(runner)


class BridgeRunnerTests(unittest.TestCase):
    def test_redacts_bearer_and_github_tokens(self) -> None:
        value = "Bearer abcdefghijklmnopqrstuvwxyz0123456789 ghp_abcdefghijklmnopqrstuvwxyz123456"
        result = runner.redact(value)
        self.assertNotIn("abcdefghijklmnopqrstuvwxyz0123456789", result)
        self.assertIn("[REDACTED]", result)
        self.assertIn("[REDACTED_GITHUB_TOKEN]", result)

    def test_redacts_named_secret_assignments(self) -> None:
        self.assertEqual(
            runner.redact("api_key=super-secret-value"),
            "api_key=[REDACTED]",
        )

    def test_tool_event_summary_omits_raw_output(self) -> None:
        event = {
            "type": "tool_use",
            "part": {
                "tool": "bash",
                "state": {
                    "status": "completed",
                    "title": "Run compositor tests",
                    "output": "private tool output",
                },
            },
        }
        summary = runner.event_summary(event)
        self.assertIn("bash", summary)
        self.assertIn("Run compositor tests", summary)
        self.assertNotIn("private tool output", summary)

    def test_text_event_is_bounded(self) -> None:
        summary = runner.event_summary({"type": "text", "part": {"text": "x" * 1000}})
        self.assertLessEqual(len(summary), 434)

    def test_atomic_state_round_trip(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "task" / "state.json"
            expected = {"task_id": "unit-test", "status": "running"}
            runner.atomic_json(path, expected)
            self.assertEqual(runner.json.loads(path.read_text(encoding="utf-8")), expected)


if __name__ == "__main__":
    unittest.main()
