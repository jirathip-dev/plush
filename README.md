# plush

Procedural SDF plush characters: the PlushSpec format, one Rust core, shader text for any host, a Swift/Metal kit, Animalese and the walker.

## Goals

- **The PlushSpec format**: versioned recipes, outfits, poses and scenes, with the maths reference and neutral conformance fixtures.
- **One Rust core** (`plushspec`): read, resolve, evaluate, rig, pose and gait, the only CPU reader.
- **The shader writer**: a plush's body as shader text and its uniform bytes, for any host's own GPU pass.
- **The Swift/Metal kit**: a stage that draws a plush on Apple platforms, over bindings to the core.
- **Animalese**: a plush's voice as notes, samples and mouth shapes.
- **The walker**: where a figure stands and its pose with the feet placed, on ground the host answers.
- **Public-ready, tagged releases**: consumers pin a semver tag.

## Non-goals

- No cast or real rooms: private characters and their rooms live in each app's own repository.
- No engine or mesher: the engine meshes and draws what the core samples. The one shared adapter to it is the `plush-loom` crate (the owner's 2026-12-14 decision); the core, the other crates and the Swift kit never depend on the engine.
- No terrain or pathfinding: the host answers the ground, one point at a time.
- No speech recognition or text to speech: the format carries a neutral voice hint, the app speaks.

## Layout

- `spec/MATH.md` — Canonical SDF primitives, polynomial `smin`, units, axes, handedness, plush fleece lighting, and shared procedural gait math
- `spec/BODY.md` — The body language a recipe's body is written in
- `spec/schemas/` (also `schema/`) — JSON Schemas (Draft 2020-12) for `.plush.json`, `.outfit.json`, `.poses.json`, `.scene.json`, `.prop.json` and a single primitive
- `spec/fixtures/` (also `fixtures/`) — Neutral bipedal test plush, outfit, poses and studio scene; the `studio` sweep and a block as props, and a yard scene placing them; the old versions under `v2/` and `v1/`; `sdf-conformance-v1.json` (one spec per primitive with expected distances, `smin`, lighting with each term on and off, gait) `body-conformance-v2.json` (the blended character's and the block's expected distances at fixed points) and `walk-conformance-v1.json` (the walker's stances over a level floor, a ramp and a kerb)
- `crates/plushspec/` — Zero-unsafe Rust crate
- `crates/plush-wgsl/` — The WGSL a host joins its shader to: a plush's body as four functions over the shared helpers, the `PlushRig` struct and its bytes
- `crates/plush-loom/` — The one adapter to the loom engine: bakes a plush into loom meshes, one list a pose, with crevice AO in the vertex colours, and maps its surfaces to loom materials
- `docs/architecture/plush-workspace/` — The workspace ADR and its slices

Private character recipes, app-specific scenes and their props live in each private app repository and load through `Plush::read`, `SceneSpec::from_json_str` and `Prop::read`.

## Verification

```bash
cargo test --workspace
./.gatekeeper/run check
```

## Releases

Versions are semver git tags; consumers pin a tag.

- A breaking schema change bumps `schema_version` and the minor version, and ships the step from the
  version before; readers convert older files and refuse a newer `schema_version`.
- A fix that changes no schema or fixture value bumps the patch version.
- `Cargo.toml`'s `version` matches the tag.
