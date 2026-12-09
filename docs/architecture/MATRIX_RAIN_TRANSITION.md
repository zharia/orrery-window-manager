# AstraSwitch Matrix Rain Transition

**Status:** Native GLES transition wired; target-hardware acceptance and glyph/drift fidelity remain tracked in [Issue #85](https://github.com/zharia/orrery-window-manager/issues/85).

## Source separation

The supplied `AstraSwitchTradeMatrix.js` is a browser custom element. Its visual matrix algorithm is separable from its trading-data functionality. ORRERY must not embed the custom element or run its remote event stream.

The following source functionality is excluded entirely:

- `sseEndpointUrl`, `EventSource`, and `connectToTradeStream`
- trade event parsing and `displayTradeInMatrix`
- price history, currency-pair hashing and trade-specific special columns
- browser custom-element lifecycle, shadow DOM and resize listeners

The extracted visual model retains the original column rain, glyph selection, color gradient and horizontal drift.

## Visual algorithm

Each animation frame first lays a black translucent trail over the prior image with alpha 0.1. The source uses a 16px monospace grid. Every column has an independently sampled speed between 0.5 and 1.5 rows per frame and begins at row 1.

The glyph alphabet is Katakana plus decimal digits:

```text
アァカサタナハマヤャラワガザダバパイィキシチニヒミリヰギジヂビピウゥクスツヌフムユュルグズブヅプエェケセテネヘメレヱゲゼデベペオォコソトノホモヨョロヲゴゾドボポヴッン0123456789
```

A random tail glyph is drawn one row above the drop in the animated gradient. A brighter leader glyph is drawn at the drop position. Columns reset to the top after crossing the output height with probability 0.025 per frame; their speed is resampled and horizontal drift is reset.

## Astra gradient

The gradient interpolates between these stops:

| Position | RGB | Hex |
| --- | --- | --- |
| 0.00 | 0, 82, 155 | `#00529B` |
| 0.25 | 0, 119, 192 | `#0077C0` |
| 0.65 | 40, 185, 245 | `#28B9F5` |
| 1.00 | 106, 223, 255 | `#6ADFFF` |

The gradient position advances by 0.0005 per frame and reverses direction at either endpoint. The leader uses the final stop colour.

## Horizontal drift

Each column has one of three states: drift left, stationary, or drift right. Every frame samples the row corresponding to its current state from this transition matrix:

```text
                left    stationary    right
left            0.995      0.004      0.001
stationary      0.100      0.800      0.100
right           0.001      0.004      0.995
```

Drift velocity is -0.15, 0, or +0.15 pixels per frame. The high diagonal probabilities create persistent lateral motion, while the stationary state permits occasional direction changes.

## ORRERY rendering contract

The native implementation uses ORRERY's selected-device GLES renderer and GPU composition. A compositor-owned pixel shader covers the output in one GPU pass; it does not issue per-glyph draw calls, allocate a software framebuffer, or perform CPU full-frame readback. The shader is compiled with the renderer and its program/texture resources are dropped before the GLES context.

Startup matrix rain is composited over the retained terminal scanout while the compositor scene becomes visible. Shutdown and VT departure matrix rain cover the last valid scene and reach opaque black before the final pageflip is retired. VT return begins from an opaque frame and reveals the scene through the same effect. The transition duration is 1.6 seconds. This changes the animation, not DRM/VT ownership or terminal handover semantics.

### Current implementation fidelity

The native CPU simulation in `rust/compositor/src/matrix_rain.rs` preserves the source's glyph repertoire, per-column speed, exact three-state Markov transition probabilities, 0.15px/frame drift, reset probability, gradient stops and 0.0005/frame reflection. It is covered by unit tests.

The current GLES shader is a GPU-side visual approximation: it uses procedural angular glyphs rather than the source's rasterised monospace Katakana, and its horizontal drift is correlated but not the exact Markov trajectory. It also models the source's 0.1 canvas trail persistence with a finite shader trail. These differences are explicit fidelity work, not a claim of pixel-identical source rendering. Target GTX 1650 acceptance remains outstanding.
