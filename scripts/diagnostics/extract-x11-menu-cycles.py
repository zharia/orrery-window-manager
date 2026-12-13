#!/usr/bin/env python3
"""Extract popup map/unmap cycles from an xscope X protocol trace (issue #90).

The trace is xscope's human-readable output (``xscope -v2``).  xscope cannot
decode XInput2 extension events (it reports "Failed to register decoder for
invalid extension event code 0"), so XI2 events appear as ``GenericEvent``
blocks with raw data words.  This script decodes them against the XI2 protocol
layouts in ``X11/extensions/XI2proto.h``:

    xXIEnterEvent / xXILeaveEvent  (evtype 7/8/9/10)
        time(4) detail(1) mode(1) sourceid(2) root(4) event(4) child(4)
        root_x/root_y/event_x/event_y (FP1616) same_screen focus buttons_len

    xXIDeviceEvent (evtype 2/3/4/5/6)
        time(4) detail(4) root(4) event(4) child(4) coords(FP1616)...

xscope prints each 4-byte group of a ``data:`` block in wire byte order, so a
word read as a big-endian integer is the field value.

Output is bounded: only the first ``--max-cycles`` popup cycles and at most
``--max-lines`` output lines are written, so the result can be pasted into a
GitHub issue comment without leaking a full session log.

Each cycle carries the popup's ``_NET_WM_WINDOW_TYPE`` (read from the
``ChangeProperty`` that sets it) so hover popups render as
``TOOLTIP_DISMISSED`` instead of being mistaken for a menu that withdrew
before its release; ``opened_by_press`` marks cycles whose map followed a
button press within 2 s.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field

XI_EVENT_NAMES = {
    1: "DeviceChanged",
    2: "KeyPress",
    3: "KeyRelease",
    4: "ButtonPress",
    5: "ButtonRelease",
    6: "Motion",
    7: "Enter",
    8: "Leave",
    9: "FocusIn",
    10: "FocusOut",
    12: "Property",
    15: "RawButtonPress",
    16: "RawButtonRelease",
    17: "RawMotion",
}

CROSSING_MODES = {0: "Normal", 1: "Grab", 2: "Ungrab", 3: "Button", 4: "Touch"}
CROSSING_DETAILS = {
    0: "Ancestor",
    1: "Virtual",
    2: "Inferior",
    3: "Nonlinear",
    4: "NonlinearVirtual",
}

MARKER_RE = re.compile(r"^(\d+\.\d+):\s+Client (\d+) -->")
SERVER_RE = re.compile(r"^(\d+\.\d+):\s+.*<-- X11 Server (\d+)")
KIND_RE = re.compile(r"\.{6,14}(REQUEST|EVENT|REPLY): (\S+)")
WORD_RE = re.compile(r"^([0-9a-f]{8})\s+---$")
WINDOW_RE = re.compile(r"\bwindow: (?:WIN|DWB) ([0-9a-fA-F]+)")
MINOR_RE = re.compile(r"minor opcode: (\d+)")
SEQ_RE = re.compile(r"sequence number: (\d+)")
ETYPE_RE = re.compile(r"event type: (\w+)")
EXT_RE = re.compile(r"extension: (\S+)")
DATA_RE = re.compile(r"data: \((\d+)\)")
PROPERTY_RE = re.compile(r"property: ATM [0-9a-f]+ <([^>]+)>")
ATOM_DATA_RE = re.compile(r"data: ATM [0-9a-f]+ <([^>]+)>")


def fp1616(word: int) -> float:
    if word >= 0x80000000:
        word -= 0x100000000
    return round(word / 65536.0, 2)


@dataclass
class Record:
    """One request, event or reply, in wire order."""

    time: str
    kind: str  # REQUEST / EVENT / REPLY
    name: str
    client: str  # "2" for Client 2 (requests) or "S2" for events to client 2
    window: str | None = None
    detail: str = ""
    property: str = ""  # ChangeProperty atom name, e.g. _NET_WM_WINDOW_TYPE
    value: str = ""  # first atom value of a ChangeProperty, e.g. ..._MENU


@dataclass
class Cycle:
    window: str
    client: str
    map_time: str
    unmap_time: str | None = None
    map_index: int = 0
    unmap_index: int = 0
    records: list[Record] = field(default_factory=list)
    release_before_unmap: bool = False
    press_before_unmap: bool = False
    enter_before_unmap: bool = False
    opened_by_press: bool = False
    window_type: str = ""
    grab_request: str = ""
    ungrab_request: str = ""


def decode_crossing(words: list[int]) -> str:
    detail = words[1] >> 24 & 0xFF
    mode = words[1] >> 16 & 0xFF
    sourceid = words[1] & 0xFFFF
    root = words[2]
    event = words[3]
    child = words[4]
    root_xy = (fp1616(words[5]), fp1616(words[6]))
    event_xy = (fp1616(words[7]), fp1616(words[8]))
    flags = words[9]
    return (
        f"event=0x{event:06x} root=0x{root:06x} child=0x{child:06x} "
        f"mode={CROSSING_MODES.get(mode, mode)} "
        f"detail={CROSSING_DETAILS.get(detail, detail)} "
        f"sourceid={sourceid} root_xy={root_xy} event_xy={event_xy} "
        f"same_screen={flags & 0xFF} focus={(flags >> 8) & 0xFF} "
        f"buttons_len={(flags >> 16) & 0xFFFF}"
    )


def decode_device(words: list[int], evtype: int) -> str:
    detail = words[1]
    root = words[2]
    event = words[3]
    child = words[4]
    event_xy = (fp1616(words[7]), fp1616(words[8]))
    return (
        f"event=0x{event:06x} root=0x{root:06x} child=0x{child:06x} "
        f"detail={detail} event_xy={event_xy}"
    )


def parse_trace(path: str) -> list[Record]:
    records: list[Record] = []
    client = "?"
    server = "?"
    time = "?"
    with open(path, errors="replace") as handle:
        lines = handle.readlines()

    index = 0
    count = len(lines)
    while index < count:
        raw = lines[index]
        line = raw.strip()

        marker = MARKER_RE.match(raw.rstrip("\n"))
        if marker:
            time, client = marker.group(1), marker.group(2)
            index += 1
            continue
        marker = SERVER_RE.match(raw.rstrip("\n"))
        if marker:
            time, server = marker.group(1), marker.group(2)
            index += 1
            continue

        kind = KIND_RE.search(line)
        if not kind:
            index += 1
            continue

        # Collect this record's detail lines (and any raw data words).
        window = None
        detail_parts: list[str] = []
        minor = None
        evtype = None
        extension = None
        words: list[int] = []
        property_name = ""
        atom_value = ""
        end = index + 1
        while end < count:
            nxt = lines[end]
            stripped = nxt.strip()
            if KIND_RE.search(stripped):
                break
            if re.match(r"^\d+\.\d+:\s", nxt):
                break
            match = DATA_RE.search(stripped)
            if match:
                wanted = int(match.group(1))
                probe = end + 1
                while probe < count and len(words) < wanted:
                    word = WORD_RE.match(lines[probe].strip())
                    if not word:
                        break
                    words.append(int(word.group(1), 16))
                    probe += 1
                end = probe
                continue
            match = WINDOW_RE.search(stripped)
            if match and window is None:
                window = match.group(1).lower()
            if kind.group(2) == "ChangeProperty":
                match = PROPERTY_RE.search(stripped)
                if match and not property_name:
                    property_name = match.group(1)
                match = ATOM_DATA_RE.search(stripped)
                if match and not atom_value:
                    atom_value = match.group(1)
            match = MINOR_RE.search(stripped)
            if match:
                minor = match.group(1)
            match = SEQ_RE.search(stripped)
            if match:
                detail_parts.append(f"seq={match.group(1)}")
            match = ETYPE_RE.search(stripped)
            if match:
                evtype = int(match.group(1), 16)
            match = EXT_RE.search(stripped)
            if match:
                extension = match.group(1)
            end += 1

        name = kind.group(2)
        if name == "XInputExtension-Request" and minor is not None:
            name = {"33": "XIGrabDevice", "34": "XIUngrabDevice"}.get(
                minor, f"XIRequest(minor {minor})"
            )
        if name == "XInputExtension-Reply":
            name = "XIReply"
        if name == "GenericEvent" and extension == "XInputExtension" and evtype:
            label = XI_EVENT_NAMES.get(evtype, f"XI{evtype}")
            if evtype in (7, 8, 9, 10) and len(words) >= 10:
                payload = decode_crossing(words)
                window = f"{words[3]:06x}"
            elif evtype in (2, 3, 4, 5, 6) and len(words) >= 10:
                payload = decode_device(words, evtype)
                window = f"{words[3]:06x}"
            else:
                payload = f"undecoded words={len(words)}"
            detail_parts.append(payload)
            name = f"XI2 {label}"
        elif name == "GenericEvent":
            name = f"GenericEvent(type {evtype})"

        who = client if kind.group(1) == "REQUEST" else f"S{server}"
        records.append(
            Record(
                time=time,
                kind=kind.group(1),
                name=name,
                client=who,
                window=window,
                detail=" ".join(detail_parts),
                property=property_name,
                value=atom_value,
            )
        )
        index = end

    return records


def find_cycles(records: list[Record], max_cycles: int) -> list[Cycle]:
    cycles: list[Cycle] = []
    open_by_window: dict[tuple[str, str], Cycle] = {}
    window_types: dict[str, str] = {}
    last_press: dict[str, str] = {}

    for position, record in enumerate(records):
        if record.kind == "EVENT" and record.name == "XI2 ButtonPress":
            last_press[record.client] = record.time
        if record.kind != "REQUEST":
            continue
        key = (record.client, record.window or "")
        if (
            record.name == "ChangeProperty"
            and record.property == "_NET_WM_WINDOW_TYPE"
            and record.value
            and record.window
        ):
            window_types[record.window] = record.value
        if record.name == "MapWindow" and record.window:
            cycle = Cycle(
                window=record.window,
                client=record.client,
                map_time=record.time,
                map_index=position,
                window_type=window_types.get(record.window, ""),
            )
            # A cycle opened by a press carries the click that triggered it;
            # hover-opened popups (tooltips) have no press within 2 s before
            # their map.  This distinguishes normal tooltip dismissal from a
            # menu that withdraws before its release.
            press_time = last_press.get(f"S{record.client}")
            if press_time is not None:
                try:
                    cycle.opened_by_press = (
                        abs(float(record.time) - float(press_time)) <= 2.0
                    )
                except ValueError:
                    pass
            open_by_window[key] = cycle
            cycles.append(cycle)
        elif record.name == "UnmapWindow" and record.window:
            cycle = open_by_window.pop(key, None)
            if cycle is None:
                continue
            cycle.unmap_time = record.time
            cycle.unmap_index = position
            if not cycle.window_type:
                cycle.window_type = window_types.get(record.window, "")
            # Only events delivered to the cycle's own client: xscope lists
            # every client's traffic in one stream.
            target = f"S{cycle.client}"
            for earlier in records[cycle.map_index : position + 1]:
                if earlier.kind != "EVENT" or earlier.client != target:
                    continue
                cycle.records.append(earlier)
                if earlier.name == "XI2 ButtonRelease":
                    cycle.release_before_unmap = True
                if earlier.name == "XI2 ButtonPress":
                    cycle.press_before_unmap = True
                if earlier.name == "XI2 Enter":
                    cycle.enter_before_unmap = True
            for request in records[cycle.map_index : position + 1]:
                if request.kind != "REQUEST" or request.client != cycle.client:
                    continue
                if request.name == "XIGrabDevice" and not cycle.grab_request:
                    cycle.grab_request = f"{request.time} {request.detail}"
                if request.name in ("XIUngrabDevice", "UngrabPointer"):
                    if not cycle.ungrab_request:
                        cycle.ungrab_request = f"{request.time} {request.name}"

    cycles = [cycle for cycle in cycles if cycle.unmap_time is not None]
    cycles.sort(key=lambda cycle: cycle.map_time)
    return cycles[:max_cycles]


def render(cycle: Cycle, max_events: int) -> list[str]:
    try:
        elapsed_ms = round(
            (float(cycle.unmap_time) - float(cycle.map_time)) * 1000.0, 1
        )
    except ValueError:
        elapsed_ms = -1.0
    if cycle.window_type.endswith("TOOLTIP"):
        # A tooltip opens on hover (no press) and closes on the next click —
        # an unmap before any release is normal here, not a failing menu cycle.
        outcome = "TOOLTIP_DISMISSED"
    elif cycle.release_before_unmap:
        outcome = "STAYED_OPEN_UNTIL_RELEASE"
    else:
        outcome = "WITHDRAWN_BEFORE_RELEASE"
    lines = [
        f"popup window=0x{cycle.window} client={cycle.client} "
        f"type={cycle.window_type or 'UNKNOWN'} "
        f"map={cycle.map_time}s unmap={cycle.unmap_time}s "
        f"map_to_unmap={elapsed_ms}ms outcome={outcome} "
        f"opened_by_press={'yes' if cycle.opened_by_press else 'no'} "
        f"press_before_unmap={'yes' if cycle.press_before_unmap else 'no'} "
        f"xi2_enter_before_unmap={'yes' if cycle.enter_before_unmap else 'no'}",
    ]
    if cycle.grab_request:
        lines.append(f"  grab:    {cycle.grab_request}")
    if cycle.ungrab_request:
        lines.append(f"  ungrab:  {cycle.ungrab_request}")
    for record in cycle.records[:max_events]:
        window = f" {record.name}(0x{record.window})" if record.window else f" {record.name}"
        suffix = f" {record.detail}" if record.detail else ""
        lines.append(f"  {record.time} {record.kind}{window}{suffix}")
    if len(cycle.records) > max_events:
        lines.append(f"  ... {len(cycle.records) - max_events} more records")
    return lines


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", help="xscope -v2 trace file")
    parser.add_argument("--max-cycles", type=int, default=8)
    parser.add_argument("--max-events", type=int, default=24)
    parser.add_argument("--max-lines", type=int, default=240)
    args = parser.parse_args()

    try:
        records = parse_trace(args.trace)
    except OSError as error:
        print(f"extract-x11-menu-cycles: cannot read {args.trace}: {error}")
        return 1

    cycles = find_cycles(records, args.max_cycles)
    if not cycles:
        print("extract-x11-menu-cycles: no map/unmap popup cycles found")
        return 0

    out: list[str] = [f"xscope cycles from {args.trace} ({len(cycles)} shown)"]
    for cycle in cycles:
        out.extend(render(cycle, args.max_events))
    text = "\n".join(out[: args.max_lines])
    if len(out) > args.max_lines:
        text += f"\n... {len(out) - args.max_lines} more lines omitted"
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
