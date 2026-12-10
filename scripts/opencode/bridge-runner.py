#!/usr/bin/env python3
"""Durable OpenCode task runner for the ORRERY GitHub bridge.

Consumes OpenCode's JSONL event stream, persists the session/task ledger, and
maintains one editable GitHub issue comment per task. Raw event output is kept
locally; GitHub receives only bounded, redacted milestone summaries.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import signal
import shutil
import subprocess
import threading
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

INTERRUPTED = False
STATE_LOCK = threading.RLock()
CHILD: subprocess.Popen[str] | None = None
SECRET_PATTERNS = [
    (re.compile(r"gh[pousr]_[A-Za-z0-9_]{20,}"), "[REDACTED_GITHUB_TOKEN]"),
    (re.compile(r"github_pat_[A-Za-z0-9_]{20,}"), "[REDACTED_GITHUB_TOKEN]"),
    (re.compile(r"(?i)(Bearer\s+)[A-Za-z0-9._~+/-]+"), r"\1[REDACTED]"),
    (re.compile(r"(?i)((?:token|password|passwd|secret|api[_-]?key)[=:]\s*)[^\s,;]+"), r"\1[REDACTED]"),
]


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def redact(value: str) -> str:
    for pattern, replacement in SECRET_PATTERNS:
        value = pattern.sub(replacement, value)
    return value


def atomic_json(path: Path, data: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix=".state-", dir=path.parent)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            json.dump(data, stream, indent=2, sort_keys=True)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, path)
    finally:
        try:
            os.unlink(temporary)
        except FileNotFoundError:
            pass


def gh(args: list[str], *, capture: bool = True) -> subprocess.CompletedProcess[str]:
    try:
        return subprocess.run(["gh", *args], text=True, capture_output=capture, check=False, timeout=15)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(["gh", *args], 124, "", "GitHub CLI request timed out after 15 seconds")
    except OSError as error:
        return subprocess.CompletedProcess(["gh", *args], 127, "", str(error))


def update_comment(state: dict[str, Any], repo: str, issue: str, state_path: Path) -> None:
    with STATE_LOCK:
        if not issue.isdigit():
            return
        task_id = state["task_id"]
        session = state.get("session_id") or "awaiting OpenCode session"
        lines = [
            f"## OpenCode task: `{task_id}`",
            "",
            f"- **Status:** {state['status']}",
            f"- **Session:** `{session}`",
            f"- **Last update:** {state.get('updated_at', now())}",
            "",
            "### Progress",
        ]
        milestones = state.get("milestones", [])[-12:]
        lines.extend(f"- {item}" for item in milestones)
        if not milestones:
            lines.append("- Task accepted; waiting for the first structured OpenCode event.")
        lines.extend(["", "<sub>Maintained by the local ORRERY bridge. Detailed transcripts remain on the execution machine.</sub>"])
        marker = f"<!-- orrery-bridge-task:{task_id} -->"
        lines.append(marker)
        body = redact("\n".join(lines))
        comment_id = state.get("progress_comment_id")
        if not comment_id:
            lookup = gh(["api", "--paginate", f"repos/{repo}/issues/{issue}/comments?per_page=100", "--jq", f'.[] | select(.body | contains("{marker}")) | .id'])
            if lookup.returncode == 0 and lookup.stdout.strip():
                try:
                    comment_id = int(lookup.stdout.strip().splitlines()[-1])
                    state["progress_comment_id"] = comment_id
                except ValueError:
                    comment_id = None
        if comment_id:
            result = gh(["api", f"repos/{repo}/issues/comments/{comment_id}", "-X", "PATCH", "-f", f"body={body}"])
        else:
            result = gh(["api", f"repos/{repo}/issues/{issue}/comments", "-f", f"body={body}"])
            if result.returncode == 0:
                try:
                    comment_id = int(json.loads(result.stdout)["id"])
                    state["progress_comment_id"] = comment_id
                except (ValueError, KeyError, TypeError, json.JSONDecodeError):
                    pass
        if result.returncode != 0:
            print(f"GitHub progress update failed: {redact(result.stderr.strip())}", file=sys.stderr)
        state["updated_at"] = now()
        atomic_json(state_path, state)


def add_milestone(state: dict[str, Any], label: str) -> None:
    with STATE_LOCK:
        label = redact(" ".join(label.split()))
        if not label:
            return
        milestones = state.setdefault("milestones", [])
        if not milestones or milestones[-1] != label:
            milestones.append(label)
            state["milestones"] = milestones[-40:]
            state["updated_at"] = now()


def require_recovery(args: argparse.Namespace, state_path: Path, reason: str, *, preserve_existing: bool = False) -> int:
    if preserve_existing and state_path.exists():
        backup = state_path.with_name(f"state.invalid-{time.time_ns()}.json")
        os.replace(state_path, backup)
    state = {
        "schema_version": 1,
        "task_id": args.task_id,
        "issue": args.issue,
        "queue_sha": args.queue_sha,
        "task_blob_sha": args.task_blob_sha,
        "status": "recovery_required",
        "session_id": None,
        "progress_comment_id": None,
        "milestones": [],
        "created_at": now(),
    }
    add_milestone(state, reason)
    atomic_json(state_path, state)
    update_comment(state, args.repo, args.issue, state_path)
    print(f"Task {args.task_id} requires manual recovery: {reason}", file=sys.stderr)
    return 75


def event_summary(event: dict[str, Any]) -> str | None:
    kind = event.get("type", "")
    part = event.get("part") or {}
    if kind == "step_start":
        return "OpenCode began a reasoning/execution step."
    if kind == "tool_use":
        tool = str(part.get("tool") or "tool")
        details = part.get("state") or {}
        title = details.get("title") or (details.get("input") or {}).get("description")
        status = details.get("status", "completed")
        return f"Tool {tool} {status}" + (f": {title}" if title else ".")
    if kind == "step_finish":
        reason = part.get("reason")
        return f"Execution step finished ({reason})." if reason else "Execution step finished."
    if kind == "error":
        error = event.get("error") or {}
        detail = (error.get("data") or {}).get("message") or error.get("name") or "unspecified error"
        return f"OpenCode reported an execution error: {detail}"
    if kind == "text":
        text = str(part.get("text") or "").strip()
        if text:
            # Preserve useful progress narration, but never publish unbounded text.
            return "Agent update: " + text[:420].replace("\n", " ")
    return None


def handle_signal(signum: int, _frame: Any) -> None:
    global INTERRUPTED
    INTERRUPTED = True
    if CHILD and CHILD.poll() is None:
        CHILD.terminate()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--state-dir", required=True, type=Path)
    parser.add_argument("--task-id", required=True)
    parser.add_argument("--issue", required=True)
    parser.add_argument("--queue-sha", required=True)
    parser.add_argument("--task-blob-sha", required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--log", required=True, type=Path)
    parser.add_argument("--prompt-file", required=True, type=Path)
    parser.add_argument("--auto", action="store_true")
    args = parser.parse_args()

    task_dir = args.state_dir / "tasks" / args.task_id
    task_dir.mkdir(parents=True, exist_ok=True)
    state_path = task_dir / "state.json"
    events_path = task_dir / "events.jsonl"
    try:
        state = json.loads(state_path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        if events_path.exists() or args.log.exists():
            return require_recovery(
                args, state_path,
                "Task state is missing but prior execution artifacts exist; automatic replay was refused.",
            )
        state = {
            "schema_version": 1,
            "task_id": args.task_id,
            "issue": args.issue,
            "queue_sha": args.queue_sha,
            "task_blob_sha": args.task_blob_sha,
            "status": "queued",
            "session_id": None,
            "progress_comment_id": None,
            "milestones": [],
            "created_at": now(),
        }
    except json.JSONDecodeError as error:
        return require_recovery(
            args, state_path,
            f"Task state is corrupt ({error}); original state was preserved and replay was refused.",
            preserve_existing=True,
        )

    if not isinstance(state, dict) or state.get("task_id") != args.task_id:
        return require_recovery(
            args, state_path,
            "Task state identity is invalid; original state was preserved and replay was refused.",
            preserve_existing=True,
        )

    if state.get("task_blob_sha") and state["task_blob_sha"] != args.task_blob_sha:
        state["status"] = "recovery_required"
        add_milestone(state, "The task file changed while reusing an existing task ID; automatic execution was refused.")
        atomic_json(state_path, state)
        update_comment(state, args.repo, args.issue, state_path)
        print("Task ID immutability violation: task content changed.", file=sys.stderr)
        return 75
    state.setdefault("queue_sha", args.queue_sha)
    state.setdefault("task_blob_sha", args.task_blob_sha)

    if state.get("status") in {"completed", "failed"}:
        print(f"Task {args.task_id} is already {state['status']}; refusing duplicate execution.")
        return 0 if state["status"] == "completed" else 1
    if state.get("status") == "recovery_required":
        print(f"Task {args.task_id} is blocked pending manual recovery; refusing replay.", file=sys.stderr)
        return 75

    prompt = args.prompt_file.read_text(encoding="utf-8")
    resume = bool(state.get("session_id")) and state.get("status") in {"running", "interrupted"}
    if state.get("status") in {"running", "interrupted"} and not state.get("session_id"):
        state["status"] = "recovery_required"
        add_milestone(state, "Bridge restarted before a session ID was durably captured; automatic replay was refused to prevent duplicate work.")
        atomic_json(state_path, state)
        update_comment(state, args.repo, args.issue, state_path)
        print("Cannot safely resume: the prior session ID was not captured. Manual reconciliation required.", file=sys.stderr)
        return 75

    command = ["opencode", "run", "--format", "json"]
    if args.auto:
        command.append("--auto")
    if resume:
        command.extend(["--session", state["session_id"]])
        prompt = (
            "Resume the existing assigned task in this same OpenCode session. "
            "Inspect the current working tree and your prior session context before proceeding. "
            "Do not repeat completed work; continue from the last durable point.\n\n" + prompt
        )
        add_milestone(state, "Bridge recovered and is resuming the existing OpenCode session.")
    command.append(prompt)

    state["status"] = "running"
    state["started_at"] = state.get("started_at", now())
    state["queue_issue"] = args.issue
    state["updated_at"] = now()
    atomic_json(state_path, state)
    update_comment(state, args.repo, args.issue, state_path)
    args.log.parent.mkdir(parents=True, exist_ok=True)
    args.log.touch(exist_ok=True)

    signal.signal(signal.SIGINT, handle_signal)
    signal.signal(signal.SIGTERM, handle_signal)
    heartbeat_stop = threading.Event()

    def publish_heartbeat() -> None:
        while not heartbeat_stop.wait(60):
            with STATE_LOCK:
                last_event = state.get("last_event_at", "no structured event received yet")
                add_milestone(state, f"Runner remains active; last structured event: {last_event}.")
                update_comment(state, args.repo, args.issue, state_path)
                print(f"[{now()}] Bridge heartbeat published for task {args.task_id}.", flush=True)

    heartbeat_thread = None
    if shutil.which("gh") and args.issue.isdigit():
        heartbeat_thread = threading.Thread(target=publish_heartbeat, name="bridge-progress-heartbeat", daemon=True)
        heartbeat_thread.start()
    last_publish = 0.0
    publish_pending = False
    malformed = 0
    exit_code = 1

    with args.log.open("a", encoding="utf-8") as transcript, events_path.open("a", encoding="utf-8") as event_log:
        transcript.write(f"\n===== bridge execution {now()} =====\n")
        transcript.flush()
        try:
            global CHILD
            CHILD = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)
            assert CHILD.stdout is not None
            for raw in CHILD.stdout:
                if INTERRUPTED:
                    break
                transcript.write(raw)
                transcript.flush()
                try:
                    event = json.loads(raw)
                    event_log.write(json.dumps(event, ensure_ascii=False) + "\n")
                    event_log.flush()
                except json.JSONDecodeError:
                    # Preserve unexpected CLI output locally; do not mistake it for structured progress.
                    malformed += 1
                    continue

                with STATE_LOCK:
                    state["last_event_at"] = now()
                    atomic_json(state_path, state)

                session_id = event.get("sessionID") or (event.get("part") or {}).get("sessionID")
                if session_id and not state.get("session_id"):
                    with STATE_LOCK:
                        state["session_id"] = session_id
                        add_milestone(state, f"OpenCode session established: {session_id}.")
                        atomic_json(state_path, state)
                    print(f"[{now()}] OpenCode session: {session_id}", flush=True)
                    publish_pending = True

                summary = event_summary(event)
                if summary:
                    add_milestone(state, summary)
                    publish_pending = True
                    print(f"[{now()}] {summary}", flush=True)

                # Coalesce bursts; publish at most once per 20 seconds, except first session ID.
                if publish_pending and (last_publish == 0 or time.monotonic() - last_publish >= 20):
                    update_comment(state, args.repo, args.issue, state_path)
                    last_publish = time.monotonic()
                    publish_pending = False

            if CHILD:
                exit_code = CHILD.wait()
        except OSError as error:
            transcript.write(f"Bridge could not start OpenCode: {error}\n")
            exit_code = 127
        finally:
            heartbeat_stop.set()
            if heartbeat_thread:
                heartbeat_thread.join(timeout=2)
            CHILD = None

    if INTERRUPTED:
        state["status"] = "interrupted"
        add_milestone(state, "Execution interrupted; the next bridge poll will resume this same session.")
        atomic_json(state_path, state)
        update_comment(state, args.repo, args.issue, state_path)
        return 74

    if publish_pending:
        update_comment(state, args.repo, args.issue, state_path)

    if exit_code == 0:
        state["status"] = "completed"
        add_milestone(state, "OpenCode exited successfully.")
    else:
        state["status"] = "failed"
        add_milestone(state, f"OpenCode exited with status {exit_code}.")
    if malformed:
        add_milestone(state, f"Captured {malformed} non-JSON output line(s) locally; structured event parsing continued.")
    state["finished_at"] = now()
    state["exit_code"] = exit_code
    atomic_json(state_path, state)
    update_comment(state, args.repo, args.issue, state_path)
    print(f"Task {args.task_id}: {state['status']} (exit {exit_code}).")
    return exit_code


if __name__ == "__main__":
    sys.exit(main())
