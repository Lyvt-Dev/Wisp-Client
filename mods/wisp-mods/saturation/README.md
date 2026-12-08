# Saturation 1.0.0

Wisp client module, API 1. Built into the engine; this package switches it on for an instance.
Needs an engine with the `saturation` module: older ones reject the package.

Scales the world's colour saturation in the world post pass, under the hand and HUD: 0% is
grey, 100% leaves the picture as it is, up to 300%. Not applied under a shader pack, which
draws the world itself.

`[saturation]` in the manifest: `level` (0.0 to 3.0), the starting value. Change it in game in
**Options > Mods > Saturation > Settings**; that value is saved in
`wisp-mods/.wisp-mod-data/saturation/saturation.json`.

Build this folder with `cargo wisp-mod build` and import `target/wisp-mod/saturation.amod` in the
launcher's **Mods > Import .amod**, or copy it into the instance's `wisp-mods/`.
