# DRM/libseat acquisition diagnostics

**Purpose:** collect comparable, reproducible evidence when ORRERY cannot acquire its selected DRM device. The procedure is non-destructive: it does not modeset, change permissions, or stop the desktop compositor. It runs as the logged-in user and uses narrowly scoped, non-interactive `sudo -n` only to read kernel DRM debugfs evidence when ordinary access is denied.

## Run locally

From the repository root, the one-command entry point is:

```sh
bash diag.sh
```

It fast-forwards the checkout, selects `/dev/dri/card1` by default, and runs the full collector. If the DRM node differs, the override is optional:

```sh
ORRERY_DRM_DEVICE=/dev/dri/card0 bash diag.sh
```

By default, the script creates `reports/diagnostics/drm-acquisition/<UTC timestamp>/` inside the repository. The report is therefore already in the working tree and ready to commit after inspection. Pass a destination directory as its first argument to override this location; relative destinations are resolved from the repository root. It records:

- user identity, supplementary groups, kernel, repository revision and relevant session environment;
- device metadata, ACL, resolved path and udev properties;
- all logind sessions for the current UID, including their seat and VT;
- foreground VT and processes using the selected node, where the utilities are installed;
- optional `drm_info` output;
- the kernel DRM debugfs client table (`drm-client-state.txt`), first as the current user and then via `sudo -n cat` if required, including client PID/master indicators where exposed; `sudo -n ls` is used only for read-only directory inspection when the table remains inaccessible;
- the DRM and GBM probes plus a non-disruptive atomic KMS `TEST_ONLY` probe, with `LIBSEAT_LOGLEVEL=debug` and `RUST_BACKTRACE=1`.

**Run as the logged-in user, not with `sudo bash diag.sh`.** The purpose is to test the actual libseat/logind session and its device hand-off. The collector invokes `sudo -n` solely for read-only access to `/sys/kernel/debug/dri/<minor>/clients` (and, on failure, its directory listing). It never prompts for a password: if non-interactive sudo is not authorised, it records that limitation and continues. It does not use sudo to open the DRM node, run either probe, mount debugfs, alter permissions, or change session state.

## Probe coverage

The script runs the probes sequentially, each in a fresh libseat session:

| Probe | What it establishes |
|---|---|
| `--probe-drm` | libseat session acquisition, device open, Smithay `DrmDeviceFd` construction (which makes Smithay's initial master attempt), DRM device construction and GBM device construction |
| `--probe-gbm-export` | The same acquisition path, followed by EGL/GLES initialisation, GBM BO allocation and DMA-BUF export |
| `--probe-kms-test-only` | Replays current mutable atomic properties for one discovered connector, its retained CRTC and a compatible primary plane through `DRM_MODE_ATOMIC_TEST_ONLY`; the kernel does not apply the request |

All three probes are non-disruptive: they do not modeset, disable connectors, submit a page flip or alter display state. The KMS probe replays the current property values; it does not test a proposed new mode, routing change or newly allocated framebuffer. It exercises the atomic ioctl and its permission/validation path, but a failure may still reflect an invalid current-state snapshot or driver-specific validation rather than DRM master ownership alone. The GBM export probe is not a wgpu import/render test and does not establish zero-copy.

## Acquisition-stage markers

The compositor prints a marker immediately before each critical operation. The terminal error identifies the failing stage:

1. `libseat session.open`
2. `Smithay DrmDeviceFd::new` (including Smithay's initial master attempt)
3. `Smithay DrmDevice::new`
4. `GBM device initialisation`

Smithay 0.4.4 attempts `SET_MASTER` inside `DrmDeviceFd::new`. ORRERY deliberately does not issue a second `SET_MASTER`: a libseat FD may have been opened by the seat broker, and a second ioctl from the receiving process can fail with `EACCES`. A failed master attempt must not prevent independent GBM allocation/export diagnostics. KMS authority is established by actual modeset/commit operations, not by retrying the same ioctl.

The GBM export probe then adds EGL/GLES, GBM allocation and DMA-BUF export stages. The KMS `TEST_ONLY` probe is a separate ioctl after read-only connector/plane discovery; its exact errno is retained in `probe-kms-test-only.txt`. Preserve the complete output; do not report only “permission denied”. The failing operation determines whether the remedy belongs to session management, DRM master ownership, GBM or EGL.

## Verified hardware probe: 2026-12-07

Report: `reports/diagnostics/drm-acquisition/20261207T165916Z/`

On the reported CachyOS 7.2.6 system, using `/dev/dri/card1` from active libseat session `seat0` on VT4:

- `--probe-drm`: passed. Smithay DRM device and GBM device initialised; atomic modesetting was reported available; connector/encoder/CRTC/primary-plane inventory completed.
- `--probe-gbm-export`: passed. EGL display/context and Smithay GLES renderer initialised; a 64×64 ARGB8888 GBM buffer was allocated and exported as a valid one-plane DMA-BUF (stride 256, offset 0).
- DRM debugfs client table was successfully collected using non-interactive, read-only `sudo -n`; all listed clients reported `master=n`.
- No KMS modeset or page-flip was committed by either probe. This report verifies device access, GBM allocation/export and EGL/GLES initialisation, but does **not** verify KMS master authority, a real modeset, presentation, wgpu import, cross-API synchronization, or Smithay buffer consumption.

The report's build emitted an unused-import warning for `DrmDeviceTrait`. That import was removed in the subsequent source commit; the cleanup's CI result is tracked separately.

## Interpreting common outcomes

- **Session creation fails:** investigate the active seat/session manager and libseat backend selection.
- **Device absent from seat inventory:** verify the selected node is the intended primary node and belongs to the active seat.
- **libseat open fails:** inspect libseat debug output, logind device ACL/FD hand-off and whether the session is active.
- **Smithay DRM construction fails:** preserve the underlying errno and investigate DRM device initialisation.
- **Smithay's initial DRM master attempt is denied:** do not assume another compositor owns master. The new client-table report can show all clients with `master=n` while the broker-owned DRM file still retains an original tgid. The table does not expose the kernel's historical `was_master` bit, so it cannot by itself explain `SET_MASTER` returning `EACCES`. Compare the client-table `tgid` with the process that received the libseat FD, and use a real KMS commit as the authority test. Device-node read/write permission does not itself establish KMS master.
- **GBM construction or allocation fails:** the DRM FD was acquired; investigate the GBM driver/device path rather than Unix ACLs.
- **EGL/GLES initialisation fails:** the DRM/GBM owner was created; investigate EGL vendor/device selection and driver compatibility.
- **DMA-BUF export fails:** preserve BO format, modifier and plane diagnostics; this is later than basic DRM acquisition.

A VT login by itself does not prove that the desktop compositor has relinquished DRM master. Compare all sessions, processes using the device, and the kernel DRM client table when available. The presence of an open FD is not proof that a process owns DRM master; use the client-table master indicator where the kernel exposes it. Conversely, `master=n` is only the current master state: it does not reveal the kernel's historical `was_master` flag or explain why a later `SET_MASTER` is denied. A related Smithay report describes deterministic `EACCES` when `DrmDeviceFd::new` attempts `SET_MASTER` on a libseat FD whose DRM file was opened by the seat broker: [Smithay issue #2167](https://github.com/Smithay/smithay/issues/2167). This is a strong lead, not yet a proven match for this machine. ORRERY now avoids repeating `SET_MASTER` and proceeds to GBM diagnostics; the first actual KMS modeset/commit remains the decisive authority test. The script does not mount debugfs or change permissions. It attempts the client-table read with `sudo` if needed; a password prompt may appear. The operation is read-only. If sudo is unavailable or access is still denied, the report explicitly records that limitation. Do not terminate the desktop session merely to make a probe pass; first establish which stage is failing.

## Returning and merging reports

Return the complete generated directory, preferably as a compressed archive. Keep each machine/run in its own directory. Do not edit the raw `*.txt` logs. Add interpretation or hypotheses to a separate note.

For a comparison, record:

- machine/GPU and kernel/driver version (avoid publishing serial numbers);
- selected DRM node and whether the desktop compositor was still running;
- active session seat/VT;
- last acquisition-stage marker;
- exact error and exit status for each probe.

The generated `REPORT.md` is a short index; the raw logs are the evidence. `summary.tsv` includes `probe-kms-test-only` alongside the DRM and GBM probes. The default report path is not ignored by Git. Commit the entire timestamped run directory under `reports/diagnostics/drm-acquisition/`; the collector transcript is named `collection.txt` so it is not excluded by the repository-wide `*.log` ignore rule. Reports should be compared by failing stage, not by the generic final error string.
