# ORRERY DRM acquisition diagnostic report

- Collected (UTC): 20261207T165508Z
- Repository revision: 59f39d3bef6d75742f91dff130718eee5332caf6
- Selected DRM node: /dev/dri/card1
- Operator: zharia

## Result summary

| Check | Result |
|---|---|
| Device/session inventory | See `inventory.txt` |
| `--probe-drm` | See `probe-drm.txt` |
| `--probe-gbm-export` | See `probe-gbm-export.txt` |

## Interpretation

Do not infer success from an earlier stage. The compositor emits explicit acquisition-stage markers. Record the last marker and the exact error line. A successful `--probe-drm` does not imply GBM allocation/export succeeded.

## Attachments

All raw command output is retained in this directory. This report is stored under `reports/diagnostics/drm-acquisition/` by default. Commit the complete run directory so reports can be compared without transcription.

## Probe summary

| Probe | Exit status | Last acquisition stage | Final error |
|---|---:|---|---|
| `probe-drm` | 1 | DRM acquisition stage: DRM master acquisition/verification | ORRERY DRM backend failed: DRM acquisition stage 'DRM master acquisition/verification' failed: Permission denied (os error 13) |
| `probe-gbm-export` | 1 | DRM acquisition stage: DRM master acquisition/verification | ORRERY DRM backend failed: DRM acquisition stage 'DRM master acquisition/verification' failed: Permission denied (os error 13) |

Machine-readable summary: `summary.tsv`.
DRM client/master evidence: `drm-client-state.txt` (when debugfs is readable).
