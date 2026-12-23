# Adding hardware references

The catalog packs in `catalog/` are the source of truth. The Rust build embeds them offline and generates the picker index. New products with the existing shapes can be added by editing a catalog pack.

## Evidence and coordinate frame

- Use an exact manufacturer/model/SKU/revision wherever available. Provide source URLs and drawing page or figure locators. Keep the model ID stable.
- State the orientation and coordinate datum. All stored values are mm. Most boards use their lower-left PCB bounding corner and bottom face. Dial uses the panel hole center and the front face of the panel.
- Each part has separate `xy` and `z` evidence records. Use `published` for printed values or direct arithmetic from those values, `drawing-estimate` for traced dimensions, `photo-estimate` for approximate photo-based geometry and `planning-assumption` when no reliable dimension is known. Record calibration and the missing information. Unknown bore diameters are `null`, never zero.
- `board-through` holes cut the base solid and appear in mounting sketches. `component-through` cuts only a located through feature such as a fan opening. `thread-nominal`, `panel-cutout` and `reference` provide sketches; they do not add unverified blind or thread depths. A separate `group` can label a secondary mounting pattern.
- Ports use the outward axis, plane coordinate and a transverse rectangle: X-facing ports use Y/Z, Y-facing use X/Z, Z-facing use X/Y. Set the face at the visible shell/opening, with evidence. Access volumes are user-defined straight travel envelopes.
- Keep catalog coordinates unrotated. The selected quarter-turn is applied consistently to the model, mounting patterns, pin rows and port references at insertion. Diameter overrides affect generated mounting geometry, and each original hole's catalog evidence remains in the record.
- Part shapes are a box, rounded rectangle, Z cylinder, Z annular ring or convex polygon extruded along Z. A polygon supplies counterclockwise `outline_xy_mm` vertices matching its declared XY bounds. Reliefs are rectangular edge cuts in a base part. Use them only with existing geometry supported by evidence.
- Fit checks are about mounting position, occupied volume and cable clearance. Avoid decoration, downloaded vendor models, copied CAD geometry, logos or drawings.

## Verification

Run Cargo formatting, native tests and Clippy, then `python tools/build.py --check` on the supported SolidCraft version. Add host cases for each new reference under `tests/host`. For mounting patterns, inspect the exact holes and their axes after creating the model. For stacks, evaluate the combined range and confirm the modeled bodies do not unintentionally overlap in the nominal configuration.

The release ZIP contains the manifest, WebAssembly component and the icons declared by the manifest.
