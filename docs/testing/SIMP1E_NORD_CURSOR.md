# Simp1e Nord cursor integration

ORRERY's software cursor uses the original Xcursor artwork from the **Simp1e Nord** theme. It does not redraw or recolour the upstream pointer.

- Theme page: https://vsthemes.org/en/cursors/static/53976-simp1e-nord.html
- Upstream project: https://gitlab.com/cursors/simp1e
- Upstream project README: https://gitlab.com/cursors/simp1e/-/blob/master/README.md
- Theme format: Xcursor
- Upstream theme licence: GPL-3.0-only (the theme is loaded as external user/system data; ORRERY does not embed or redistribute its assets).

## Install

Install/extract the Simp1e Nord theme into a standard Xcursor theme search directory. Preferred user-local location:

`~/.local/share/icons/Simp1e Nord/`

The directory must contain `index.theme` and `cursors/`. A system installation under `/usr/share/icons/` is also discovered by the Xcursor theme resolver.

The exact internal directory name is significant. If the archive uses another name, set `ORRERY_CURSOR_THEME` to that directory name.

## Runtime selection

The compositor defaults to:

`ORRERY_CURSOR_THEME="Simp1e Nord"`

Override it without changing source:

```bash
ORRERY_CURSOR_THEME="Simp1e Nord" bash show.sh
```

The compositor resolves the theme through Xcursor's standard search paths, loads the `left_ptr` (or `default` / `arrow`) image, selects the closest nominal size at or above 48 pixels, imports its RGBA pixels into the generation-owned GLES renderer and preserves its hotspot.

The texture is owned by the same DRM/GBM/EGL resource generation as the renderer and is released with that generation. Both the diagnostic monitor and mapped-client render paths composite this cursor.

If the theme cannot be found, the compositor logs the missing theme and retains the procedural diagnostic cursor as a temporary fallback. This is deliberately visible in the log; it is not evidence that Simp1e Nord was loaded.

## Evidence and remaining work

A successful load must emit a line beginning:

`Cursor theme loaded: theme="Simp1e Nord" asset=...`

Physical acceptance still requires the user to confirm that the expected artwork is visible and follows mouse movement on the target display. Animated Xcursor frame sequencing, cursor-role selection (text, hand, resize, busy), client cursor-surface requests, and pointer focus/button delivery are separate follow-on work.
