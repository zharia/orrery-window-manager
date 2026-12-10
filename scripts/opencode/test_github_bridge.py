#!/usr/bin/env python3
"""End-to-end regression test for GitHub queue polling and task dispatch."""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


def run(command: list[str], *, cwd: Path, env: dict[str, str] | None = None) -> str:
    result = subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)
    if result.returncode:
        raise AssertionError(
            f"Command failed ({result.returncode}): {' '.join(command)}\n"
            f"stdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    return result.stdout


class GithubBridgeIntegrationTests(unittest.TestCase):
    def test_queue_task_is_dispatched_instead_of_exiting_on_unset_prompt(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            remote = root / "origin.git"
            checkout = root / "checkout"
            fake_bin = root / "bin"
            fake_bin.mkdir()

            run(["git", "init", "--bare", str(remote)], cwd=root)
            run(["git", "init", "-b", "main", str(checkout)], cwd=root)
            run(["git", "config", "user.name", "Bridge Test"], cwd=checkout)
            run(["git", "config", "user.email", "bridge-test@example.invalid"], cwd=checkout)

            scripts = checkout / "scripts" / "opencode"
            scripts.mkdir(parents=True)
            for filename in ("github-bridge.sh", "bridge-runner.py", "bridge-status.py"):
                shutil.copy2(HERE / filename, scripts / filename)
            run(["git", "add", "scripts"], cwd=checkout)
            run(["git", "commit", "-m", "fixture bridge scripts"], cwd=checkout)
            run(["git", "remote", "add", "origin", str(remote)], cwd=checkout)

            run(["git", "checkout", "-b", "opencode/queue"], cwd=checkout)
            queue = checkout / "opencode" / "queue"
            (queue / "tasks").mkdir(parents=True)
            task_id = "bridge-prompt-regression"
            task = "---\nissue: 12\n---\n\n# Bridge fixture task\n\nDispatch this exact task body.\n"
            (queue / "INDEX").write_text(task_id + "\n", encoding="utf-8")
            (queue / "tasks" / f"{task_id}.md").write_text(task, encoding="utf-8")
            run(["git", "add", "opencode"], cwd=checkout)
            run(["git", "commit", "-m", "fixture queued task"], cwd=checkout)
            run(["git", "push", "origin", "opencode/queue"], cwd=checkout)
            run(["git", "checkout", "main"], cwd=checkout)

            opencode = fake_bin / "opencode"
            opencode.write_text(
                "#!/usr/bin/env python3\n"
                "import json, os, sys\n"
                "with open(os.environ['BRIDGE_PROMPT_CAPTURE'], 'w', encoding='utf-8') as f: "
                "f.write(sys.argv[-1])\n"
                "print(json.dumps({'type':'step_start','sessionID':'ses_bridge_fixture','part':{}}), flush=True)\n"
                "print(json.dumps({'type':'step_finish','sessionID':'ses_bridge_fixture','part':{'reason':'stop'}}), flush=True)\n",
                encoding="utf-8",
            )
            gh = fake_bin / "gh"
            gh.write_text(
                "#!/usr/bin/env python3\n"
                "import json, sys\n"
                "args = sys.argv[1:]\n"
                "if args[:2] == ['auth', 'status']: raise SystemExit(0)\n"
                "if args and args[0] == 'issue': raise SystemExit(0)\n"
                "if args and args[0] == 'api':\n"
                "  if any('/issues/12/comments' in item and '?' not in item for item in args): "
                "print(json.dumps({'id': 321}))\n"
                "  raise SystemExit(0)\n"
                "raise SystemExit(0)\n",
                encoding="utf-8",
            )
            opencode.chmod(0o755)
            gh.chmod(0o755)

            env = os.environ.copy()
            env["PATH"] = str(fake_bin) + os.pathsep + env.get("PATH", "")
            env["BRIDGE_PROMPT_CAPTURE"] = str(root / "captured-prompt.txt")
            env["ORRERY_GITHUB_REPOSITORY"] = "zharia/orrery-window-manager"

            output = run(
                ["bash", "scripts/opencode/github-bridge.sh", "once"],
                cwd=checkout,
                env=env,
            )
            self.assertIn(f"Task {task_id} completed.", output)
            self.assertEqual((root / "captured-prompt.txt").read_text(encoding="utf-8"), task)
            state_path = checkout / ".git" / "opencode-bridge" / "tasks" / task_id / "state.json"
            state = json.loads(state_path.read_text(encoding="utf-8"))
            self.assertEqual(state["status"], "completed")
            self.assertEqual(state["session_id"], "ses_bridge_fixture")
            self.assertTrue((checkout / ".git" / "opencode-bridge" / "completed" / task_id).exists())

            # The normal watcher must survive a successful task and poll again.
            # timeout status 124 is expected: it terminates a healthy long-running watcher.
            watch = subprocess.run(
                ["timeout", "2s", "bash", "scripts/opencode/github-bridge.sh"],
                cwd=checkout,
                env=env,
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(watch.returncode, 124, msg=f"stdout:\n{watch.stdout}\nstderr:\n{watch.stderr}")
            self.assertGreaterEqual(
                watch.stdout.count("Checking opencode/queue..."),
                1,
                msg=f"Watcher did not poll repeatedly:\n{watch.stdout}\n{watch.stderr}",
            )


if __name__ == "__main__":
    unittest.main()
