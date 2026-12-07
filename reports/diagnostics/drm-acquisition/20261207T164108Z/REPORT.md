# ORRERY DRM acquisition diagnostic report

- Collected (UTC): 20261207T164108Z
- Repository revision: d7eb7731bcf7b51fd39a852107a9c9a051c885ca
- Selected DRM node: /dev/dri/card1
- Operator: zharia

## Result summary

| Check | Result |
|---|---|
| Device/session inventory | See  |
|  | See  |
|  | See  |

## Interpretation

Do not infer success from an earlier stage. The compositor emits explicit acquisition-stage markers. Record the last marker and the exact error line. A successful  does not imply GBM allocation/export succeeded.

## Attachments

All raw command output is retained in this directory. This report is stored under  by default. Commit the complete run directory so reports can be compared without transcription.

## Probe summary

| Probe | Exit status | Last acquisition stage | Final error |
|---|---:|---|---|
| `probe-drm` | 1 | DRM acquisition stage: DRM master acquisition/verification | ORRERY DRM backend failed: DRM acquisition stage 'DRM master acquisition/verification' failed: Permission denied (os error 13) |
| `probe-gbm-export` | 1 | DRM acquisition stage: DRM master acquisition/verification | ORRERY DRM backend failed: DRM acquisition stage 'DRM master acquisition/verification' failed: Permission denied (os error 13) |

Machine-readable summary: .
