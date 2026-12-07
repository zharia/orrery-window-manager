# Simp1e Nord cursor integration

ORRERY's software cursor uses the original Xcursor artwork from the **Simp1e Nord** theme. It does not redraw or recolour the upstream pointer.

- Theme page: https://vsthemes.org/en/cursors/static/53976-simp1e-nord.html
- Upstream project: https://gitlab.com/cursors/simp1e
- Upstream project README: https://gitlab.com/cursors/simp1e/-/blob/master/README.md
- Theme format: Xcursor
- Upstream theme licence: GPL-3.0-only (the theme is loaded as external user/system data; ORRERY does not embed or redistribute its assets).

## Install

Run the repository installer:

```bash
bash scripts/install-simp1e-nord-cursor.sh
```

The installer downloads the **compiled theme artifacts** from the upstream GitLab `build-tag` job for tag `20250223`. The source-code archive is not sufficient: it contains theme-generation sources rather than the compiled Xcursor files. The installer therefore unpacks the CI artifact and its nested theme archives, then locates a Nord theme by its `index.theme` metadata and `cursors/left_ptr` payload.

The theme is installed user-locally at:

`~/.local/share/icons/Simp1e Nord/`

No `sudo`, package-manager changes, or system-wide writes are used. If a previous installation exists, it is preserved as a timestamped backup before replacement.

Optional overrides:

- `ORRERY_CURSOR_THEME_TAG`: upstream GitLab tag (default: `20250223`)
- `ORRERY_CURSOR_THEME`: installed directory and runtime theme name (default: `Simp1e Nord`)

## Runtime selection

The compositor defaults to:

`ORRERY_CURSOR_THEME="Simp1e Nord"`

Override it without changing source:

```bash
ORRERY_CURSOR_THEME="Simp1e Nord" bash show.sh
```

The compositor resolves the theme through Xcursor's standard search paths, loads the `left_ptr` (or `default` / `arrow`) image, selects the closest nominal size at or above 48 pixels, imports its RGBA pixels into the generation-owned GLES renderer and preserves its hotspot.

The texture is owned by the same DRM/GBM/EGL resource generation as the renderer and is released with that generation. Both the diagnostic monitor and mapped-client render paths composite this cursor.

The imported texture is currently drawn over the clear-based high-contrast pointer. This deliberately preserves a visible pointer even if the target GLES driver accepts the imported texture but fails to composite it. The clear-based pointer is a visibility safety net, not proof that the upstream texture itself is visible. If the theme cannot be found, the compositor logs the missing theme and uses the clear-based pointer alone.

## Evidence and remaining work

A successful load must emit a line beginning:

`Cursor theme loaded: theme="Simp1e Nord" asset=...`

Physical acceptance still requires the user to confirm that the expected artwork is visible and follows mouse movement on the target display. Animated Xcursor frame sequencing, cursor-role selection (text, hand, resize, busy), client cursor-surface requests, and pointer focus/button delivery are separate follow-on work.
