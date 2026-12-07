# DRM/libseat acquisition diagnostics

**Purpose:** collect comparable, reproducible evidence when ORRERY cannot acquire its selected DRM device. The procedure is non-destructive: it does not modeset, change permissions, stop the desktop compositor, or require root.

## Run locally

From the repository root:

```sh
ORRERY_DRM_DEVICE=/dev/dri/by-path/pci-0000:26:00.0-card \
  bash scripts/diagnostics/drm-acquisition.sh
```

If the PCI path differs, use the correct primary node. For example:

```sh
ORRERY_DRM_DEVICE=/dev/dri/card1 bash scripts/diagnostics/drm-acquisition.sh
```

By default, the script creates `reports/diagnostics/drm-acquisition/<UTC timestamp>/` inside the repository. The report is therefore already in the working tree and ready to commit after inspection. Pass a destination directory as its first argument to override this location; relative destinations are resolved from the repository root. It records:

- user identity, supplementary groups, kernel, repository revision and relevant session environment;
- device metadata, ACL, resolved path and udev properties;
- all logind sessions for the current UID, including their seat and VT;
- foreground VT and processes using the selected node, where the utilities are installed;
- optional `drm_info` output;
- the kernel DRM debugfs client table (`drm-client-state.txt`) when it is already mounted and readable, including client PID/master indicators where exposed;
- both ORRERY acquisition probes, with `LIBSEAT_LOGLEVEL=debug` and `RUST_BACKTRACE=1`.

**Run as the logged-in user, not with sudo.** The purpose is to test the actual libseat/logind session and its device hand-off. Running as root changes the conditions being diagnosed.

## Probe coverage

The script runs the probes sequentially, each in a fresh libseat session:

| Probe | What it establishes |
|---|---|
| `--probe-drm` | libseat session acquisition, seat device discovery, libseat device open, Smithay DRM device construction, DRM master acquisition and GBM device construction |
| `--probe-gbm-export` | The same acquisition path, followed by EGL/GLES initialisation, GBM BO allocation and DMA-BUF export |

The probes do not intentionally modeset or disable connectors. The GBM export probe is not a wgpu import/render test and does not establish zero-copy.

## Acquisition-stage markers

The compositor prints a marker immediately before each critical operation. The terminal error identifies the failing stage:

1. `libseat session.open`
2. `Smithay DrmDevice::new`
3. `DRM master acquisition/verification`
4. `GBM device initialisation`

The GBM export probe then adds EGL/GLES, GBM allocation and DMA-BUF export stages. Preserve the complete output; do not report only “permission denied”. The failing operation determines whether the remedy belongs to session management, DRM master ownership, GBM or EGL.

## Interpreting common outcomes

- **Session creation fails:** investigate the active seat/session manager and libseat backend selection.
- **Device absent from seat inventory:** verify the selected node is the intended primary node and belongs to the active seat.
- **libseat open fails:** inspect libseat debug output, logind device ACL/FD hand-off and whether the session is active.
- **Smithay DRM construction fails:** preserve the underlying errno and investigate DRM device initialisation.
- **DRM master acquisition fails:** another compositor or DRM client may own master. Check whether a desktop compositor is still active on the same GPU. Device-node read/write permission does not grant DRM master.
- **GBM construction or allocation fails:** the DRM FD was acquired; investigate the GBM driver/device path rather than Unix ACLs.
- **EGL/GLES initialisation fails:** the DRM/GBM owner was created; investigate EGL vendor/device selection and driver compatibility.
- **DMA-BUF export fails:** preserve BO format, modifier and plane diagnostics; this is later than basic DRM acquisition.

A VT login by itself does not prove that the desktop compositor has relinquished DRM master. Compare all sessions, processes using the device, and the kernel DRM client table when available. The presence of an open FD is not proof that a process owns DRM master; use the client table master indicator where the kernel exposes it. Debugfs is not mounted and permissions are not changed by this script. If the table is unavailable, the report explicitly records that limitation. Do not terminate the desktop session merely to make a probe pass; first establish which stage is failing.

## Returning and merging reports

Return the complete generated directory, preferably as a compressed archive. Keep each machine/run in its own directory. Do not edit the raw `*.txt` logs. Add interpretation or hypotheses to a separate note.

For a comparison, record:

- machine/GPU and kernel/driver version (avoid publishing serial numbers);
- selected DRM node and whether the desktop compositor was still running;
- active session seat/VT;
- last acquisition-stage marker;
- exact error and exit status for each probe.

The generated `REPORT.md` is a short index; the raw logs are the evidence. The default report path is not ignored by Git. Commit the entire timestamped run directory under `reports/diagnostics/drm-acquisition/`; the collector transcript is named `collection.txt` so it is not excluded by the repository-wide `*.log` ignore rule. Reports should be compared by failing stage, not by the generic final error string.
