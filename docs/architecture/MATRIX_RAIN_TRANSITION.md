# AstraSwitch Matrix Rain Transition

**Status:** Source algorithm extracted; native renderer integration tracked in [Issue #85](https://github.com/zharia/orrery-window-manager/issues/85).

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

The native implementation is to use ORRERY's selected-device GLES renderer and GPU composition. The source's canvas drawing is not copied literally into a browser, and the transition must not introduce CPU full-frame readback or software framebuffer presentation.

Startup matrix rain is composited over the retained terminal scanout while the compositor scene becomes visible. Shutdown matrix rain is composited over the last valid scene and reaches black before the final pageflip is retired. This is an animation replacement for the plain fade, not a change to DRM/VT ownership or the terminal handover contract.
