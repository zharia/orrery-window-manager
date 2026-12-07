# ORRERY DRM acquisition diagnostic report

- Collected (UTC): 20261207T163616Z
- Repository revision: 8a8ecbf185748305961ff1040c1c0e058d63736c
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

All raw command output is retained in this directory. Please return the complete directory (or archive it) so reports can be compared without transcription.

## Probe summary

| Probe | Exit status | Last acquisition stage | Final error |
|---|---:|---|---|
| `probe-drm` | 1 | DRM acquisition stage: DRM master acquisition/verification | ORRERY DRM backend failed: DRM acquisition stage 'DRM master acquisition/verification' failed: Permission denied (os error 13) |
| `probe-gbm-export` | 1 | DRM acquisition stage: DRM master acquisition/verification | ORRERY DRM backend failed: DRM acquisition stage 'DRM master acquisition/verification' failed: Permission denied (os error 13) |

Machine-readable summary: .
