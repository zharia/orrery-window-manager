# ORRERY DRM acquisition diagnostic report

- Collected (UTC): 20261207T165916Z
- Repository revision: 8ec4ef643b23e518007b4abf5c1a7773f111f69f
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
| `probe-drm` | 0 | DRM acquisition stage: GBM device initialisation | none |
| `probe-gbm-export` | 0 | DRM acquisition stage: GBM DMA-BUF export | none |

Machine-readable summary: `summary.tsv`.
DRM client/master evidence: `drm-client-state.txt` (when debugfs is readable).
