"""Evaluation-only Unix-socket OpenUSD scene service.

This process exists to measure and verify the Node/OpenUSD process boundary.
It is not a production service or a production binding decision.
"""
from __future__ import annotations

import argparse
import json
import os
import signal
import socket
import stat
import struct
import sys
import uuid
from pathlib import Path
from typing import Any

from stage import OpenUsdStage

MAX_FRAME_BYTES = 1_048_576
MAX_JSON_DEPTH = 64
PROTOCOL_VERSION = 1


class ProtocolError(ValueError):
    pass


def _unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise ProtocolError(f"duplicate JSON object key: {key}")
        result[key] = value
    return result


def _reject_constant(value: str) -> None:
    raise ProtocolError(f"non-finite JSON number is forbidden: {value}")


def _check_depth(value: Any, depth: int = 0) -> None:
    if depth > MAX_JSON_DEPTH:
        raise ProtocolError("JSON nesting limit exceeded")
    if isinstance(value, dict):
        for child in value.values():
            _check_depth(child, depth + 1)
    elif isinstance(value, list):
        for child in value:
            _check_depth(child, depth + 1)


def _recv_exact(connection: socket.socket, length: int) -> bytes | None:
    chunks = bytearray()
    while len(chunks) < length:
        try:
            chunk = connection.recv(length - len(chunks))
        except socket.timeout:
            continue
        if not chunk:
            if not chunks:
                return None
            raise ProtocolError("truncated IPC frame")
        chunks.extend(chunk)
    return bytes(chunks)


def _receive_frame(connection: socket.socket) -> dict[str, Any] | None:
    header = _recv_exact(connection, 4)
    if header is None:
        return None
    length = struct.unpack(">I", header)[0]
    if length == 0 or length > MAX_FRAME_BYTES:
        raise ProtocolError("invalid IPC frame length")
    payload = _recv_exact(connection, length)
    if payload is None:
        raise ProtocolError("missing IPC frame payload")
    try:
        value = json.loads(
            payload.decode("utf-8", errors="strict"),
            object_pairs_hook=_unique_object,
            parse_constant=_reject_constant,
        )
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ProtocolError("IPC frame is not valid UTF-8 JSON") from error
    _check_depth(value)
    if not isinstance(value, dict):
        raise ProtocolError("IPC frame root must be an object")
    return value


def _send_frame(connection: socket.socket, value: dict[str, Any]) -> None:
    payload = json.dumps(
        value,
        ensure_ascii=False,
        allow_nan=False,
        separators=(",", ":"),
    ).encode("utf-8")
    if not payload or len(payload) > MAX_FRAME_BYTES:
        raise ProtocolError("IPC response exceeds frame size limit")
    connection.sendall(struct.pack(">I", len(payload)) + payload)


def _valid_envelope(value: dict[str, Any]) -> bool:
    if (
        value.get("protocolVersion") != PROTOCOL_VERSION
        or not isinstance(value.get("messageId"), str)
        or not value["messageId"]
        or not isinstance(value.get("correlationId"), str)
        or not value["correlationId"]
        or isinstance(value.get("sequence"), bool)
        or not isinstance(value.get("sequence"), int)
        or value["sequence"] < 0
        or not isinstance(value.get("payload"), dict)
    ):
        return False
    if value.get("kind") == "command":
        return isinstance(value.get("command"), str) and bool(value["command"])
    if value.get("kind") == "query":
        return isinstance(value.get("query"), str) and bool(value["query"])
    return False


def _response_base(request: dict[str, Any], sequence: int) -> dict[str, Any]:
    return {
        "protocolVersion": PROTOCOL_VERSION,
        "messageId": str(uuid.uuid4()),
        "correlationId": request["correlationId"],
        "sequence": sequence,
    }


def _peer_credentials(connection: socket.socket) -> tuple[int, int, int]:
    if not hasattr(socket, "SO_PEERCRED"):
        raise ProtocolError("Linux SO_PEERCRED is required by the evaluation service")
    size = struct.calcsize("3i")
    return struct.unpack("3i", connection.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, size))


def _handle_connection(
    connection: socket.socket,
    stage: OpenUsdStage,
    expected_peer_pid: int,
) -> None:
    peer_pid, peer_uid, peer_gid = _peer_credentials(connection)
    if (
        peer_pid != expected_peer_pid
        or peer_uid != os.getuid()
        or peer_gid != os.getgid()
    ):
        raise ProtocolError("IPC peer credentials do not match the launching Node process")

    connection.settimeout(0.25)
    hello = _receive_frame(connection)
    if (
        hello is None
        or hello.get("kind") != "hello"
        or isinstance(hello.get("minimumVersion"), bool)
        or not isinstance(hello.get("minimumVersion"), int)
        or isinstance(hello.get("maximumVersion"), bool)
        or not isinstance(hello.get("maximumVersion"), int)
        or hello["minimumVersion"] > PROTOCOL_VERSION
        or hello["maximumVersion"] < PROTOCOL_VERSION
        or not isinstance(hello.get("nonce"), str)
        or not 16 <= len(hello["nonce"]) <= 128
    ):
        raise ProtocolError("invalid or incompatible IPC hello")

    _send_frame(connection, {
        "kind": "welcome",
        "selectedVersion": PROTOCOL_VERSION,
        "nonce": hello["nonce"],
    })

    response_sequence = 0
    while True:
        request = _receive_frame(connection)
        if request is None:
            return
        if not _valid_envelope(request):
            raise ProtocolError("invalid IPC request envelope")

        try:
            if request["kind"] == "command" and request["command"] == "scene.apply-mutation":
                mutation = request["payload"].get("mutation")
                result = stage.apply_scene_mutation(mutation)
                _send_frame(connection, {
                    **_response_base(request, response_sequence),
                    "kind": "ack",
                    "accepted": True,
                    "duplicate": False,
                })
                response_sequence += 1
                _send_frame(connection, {
                    **_response_base(request, response_sequence),
                    "kind": "event",
                    "event": "scene.mutation-result",
                    "payload": result,
                })
                response_sequence += 1
            elif request["kind"] == "query" and request["query"] == "scene.reconcile-domain-projection":
                projection = request["payload"].get("projection")
                snapshot = stage.reconcile_domain_projection(projection)
                _send_frame(connection, {
                    **_response_base(request, response_sequence),
                    "kind": "ack",
                    "accepted": True,
                    "duplicate": False,
                })
                response_sequence += 1
                _send_frame(connection, {
                    **_response_base(request, response_sequence),
                    "kind": "snapshot",
                    "snapshotVersion": 2,
                    "payload": snapshot,
                })
                response_sequence += 1
            elif request["kind"] == "query" and request["query"] == "scene.get-snapshot":
                snapshot = stage.snapshot()
                _send_frame(connection, {
                    **_response_base(request, response_sequence),
                    "kind": "ack",
                    "accepted": True,
                    "duplicate": False,
                })
                response_sequence += 1
                _send_frame(connection, {
                    **_response_base(request, response_sequence),
                    "kind": "snapshot",
                    "snapshotVersion": 1,
                    "payload": snapshot,
                })
                response_sequence += 1
            else:
                raise ProtocolError("unsupported scene command or query")
        except Exception as error:
            _send_frame(connection, {
                **_response_base(request, response_sequence),
                "kind": "error",
                "error": {
                    "code": "scene-operation-failed",
                    "message": f"{type(error).__name__}: {error}",
                    "retryable": False,
                },
            })
            response_sequence += 1


def serve(socket_path: Path, stage_path: Path, expected_peer_pid: int) -> None:
    parent = socket_path.parent
    parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    parent_stat = parent.stat()
    if parent_stat.st_uid != os.getuid() or stat.S_IMODE(parent_stat.st_mode) & 0o077:
        raise PermissionError("scene socket directory must be owned by the service user and mode 0700")
    if socket_path.exists():
        raise FileExistsError("refusing to replace an existing scene socket path")

    stage = OpenUsdStage.create(stage_path, "scene-main")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(str(socket_path))
    os.chmod(socket_path, 0o600)
    listener.listen(4)
    listener.settimeout(0.25)
    stopping = False

    def stop_handler(_signum: int, _frame: Any) -> None:
        nonlocal stopping
        stopping = True
        listener.close()

    signal.signal(signal.SIGTERM, stop_handler)
    signal.signal(signal.SIGINT, stop_handler)

    try:
        while not stopping:
            try:
                connection, _ = listener.accept()
            except socket.timeout:
                continue
            except OSError:
                if stopping:
                    break
                raise
            with connection:
                try:
                    _handle_connection(connection, stage, expected_peer_pid)
                except (OSError, ProtocolError):
                    # A malformed or unauthorised peer is isolated to its connection.
                    continue
    finally:
        try:
            listener.close()
        except OSError:
            pass
        try:
            socket_path.unlink()
        except FileNotFoundError:
            pass


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--socket", required=True, type=Path)
    parser.add_argument("--stage", required=True, type=Path)
    parser.add_argument("--expected-peer-pid", type=int, default=os.getppid())
    arguments = parser.parse_args()
    serve(arguments.socket, arguments.stage, arguments.expected_peer_pid)
    return 0


if __name__ == "__main__":
    sys.exit(main())
