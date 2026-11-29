# Head Glow 1.0.0

Wisp client module, API 1. Built into the engine; this package switches it on for an instance.
Needs an engine with the `head_glow` module: older ones reject the package.

Placed player heads (on the floor and on walls, within 64 blocks) are drawn at full brightness
without shading, with a coloured outline, and light up the blocks around them. The outline is
depth-tested, so heads are not shown through walls. The light is visual only and shares the 16
dynamic lights nearest the camera.

`[head_glow]` in the manifest: `color` (0xRRGGBB, the outline), `light` (0 to 15, 0 for none) and
`outline` (true/false; with Wisp's Fullbright on, the outline is most of what shows).

Build this folder with `cargo wisp-mod build` and import `target/wisp-mod/head_glow.amod` in the
launcher's **Mods > Import .amod**, or copy it into the instance's `wisp-mods/`.
