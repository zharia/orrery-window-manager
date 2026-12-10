#!/usr/bin/env python3
"""Focused unit tests for the ORRERY OpenCode bridge runner."""
from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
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


    def test_runner_persists_session_and_updates_progress_comment(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fake_bin = root / "bin"
            fake_bin.mkdir()
            opencode = fake_bin / "opencode"
            opencode.write_text(
                "#!/usr/bin/env python3\n"
                "import json, sys\n"
                "events = [\n"
                " {'type':'step_start','sessionID':'ses_fixture','part':{}},\n"
                " {'type':'text','sessionID':'ses_fixture','part':{'text':'Inspecting the fixture'}},\n"
                " {'type':'tool_use','sessionID':'ses_fixture','part':{'tool':'read','state':{'status':'completed','title':'Read fixture'}}},\n"
                " {'type':'step_finish','sessionID':'ses_fixture','part':{'reason':'stop'}},\n"
                "]\n"
                "for event in events: print(json.dumps(event))\n",
                encoding="utf-8",
            )
            gh = fake_bin / "gh"
            gh.write_text(
                "#!/usr/bin/env python3\n"
                "import json, os, sys\n"
                "args = sys.argv[1:]\n"
                "with open(os.environ['GH_CALLS'], 'a', encoding='utf-8') as stream: stream.write(json.dumps(args) + '\\n')\n"
                "if '--paginate' not in args and any('comments' in arg for arg in args): print(json.dumps({'id': 321}))\n",
                encoding="utf-8",
            )
            opencode.chmod(0o755)
            gh.chmod(0o755)

            state_dir = root / "state"
            log = root / "task.log"
            prompt = root / "prompt.txt"
            prompt.write_text("Execute the fixture task.", encoding="utf-8")
            env = os.environ.copy()
            env["PATH"] = str(fake_bin) + os.pathsep + env.get("PATH", "")
            env["GH_CALLS"] = str(root / "gh-calls.jsonl")

            result = subprocess.run(
                [
                    sys.executable,
                    str(MODULE_PATH),
                    "--state-dir", str(state_dir),
                    "--task-id", "fixture-task",
                    "--issue", "12",
                    "--queue-sha", "queue-sha",
                    "--task-blob-sha", "task-blob-sha",
                    "--repo", "owner/repo",
                    "--log", str(log),
                    "--prompt-file", str(prompt),
                ],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            state = json.loads((state_dir / "tasks" / "fixture-task" / "state.json").read_text(encoding="utf-8"))
            self.assertEqual(state["status"], "completed")
            self.assertEqual(state["session_id"], "ses_fixture")
            self.assertEqual(state["queue_sha"], "queue-sha")
            self.assertEqual(state["task_blob_sha"], "task-blob-sha")
            self.assertEqual(state["progress_comment_id"], 321)
            self.assertTrue(state["finished_at"])
            self.assertEqual(len((state_dir / "tasks" / "fixture-task" / "events.jsonl").read_text(encoding="utf-8").splitlines()), 4)
            calls = (root / "gh-calls.jsonl").read_text(encoding="utf-8")
            self.assertIn("PATCH", calls)

    def test_atomic_state_round_trip(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "task" / "state.json"
            expected = {"task_id": "unit-test", "status": "running"}
            runner.atomic_json(path, expected)
            self.assertEqual(runner.json.loads(path.read_text(encoding="utf-8")), expected)


if __name__ == "__main__":
    unittest.main()
