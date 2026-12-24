# plush

Procedural SDF plush characters: the PlushSpec format, one Rust core, WGSL shader generation (`wgpu`), Animalese, and the `plush-loom` adapter.

## Goals

- **The PlushSpec format**: versioned recipes, outfits, poses and scenes, with the maths reference and neutral conformance fixtures.
- **One Rust core** (`plushspec`): read, resolve, evaluate, rig, pose and gait, the only CPU reader.
- **The shader writer**: a plush's body as shader text and its uniform bytes, for any host's own GPU pass.
- **Animalese**: a plush's voice as notes, samples and mouth shapes.
- **The walker**: where a figure stands and its pose with the feet placed, on ground the host answers.
- **Public-ready, tagged releases**: consumers pin a semver tag.

## Non-goals

- No cast or real rooms: private characters and their rooms live in each app's own repository.
- No engine or mesher: the engine meshes and draws what the core samples. The one shared adapter to it is the `plush-loom` crate (the owner's 2026-12-14 decision); the core and the other crates never depend on the engine.
- No terrain or pathfinding: the host answers the ground, one point at a time.
- No speech recognition or text to speech: the format carries a neutral voice hint, the app speaks.

## Layout

- `spec/MATH.md` — Canonical SDF primitives, polynomial `smin`, units, axes, handedness, plush fleece lighting, and shared procedural gait math
- `spec/BODY.md` — The body language a recipe's body is written in
- `spec/schemas/` (also `schema/`) — JSON Schemas (Draft 2020-12) for `.plush.json`, `.outfit.json`, `.poses.json`, `.scene.json`, `.prop.json` and a single primitive
- `spec/fixtures/` (also `fixtures/`) — Neutral bipedal test plush, outfit, poses and studio scene; the `studio` sweep and a block as props, and a yard scene placing them; the old versions under `v2/` and `v1/`; `sdf-conformance-v1.json` (one spec per primitive with expected distances, `smin`, lighting with each term on and off, gait) `body-conformance-v2.json` (the blended character's and the block's expected distances at fixed points) and `walk-conformance-v1.json` (the walker's stances over a level floor, a ramp and a kerb)
- `crates/plushspec/` — Zero-unsafe Rust crate
- `crates/plush-animalese/` — Pure-Rust procedural Animalese voice synthesis and visemes
- `crates/plush-wgsl/` — The WGSL a host joins its shader to: a plush's body as four functions over the shared helpers, the `PlushRig` struct and its bytes
- `crates/plush-loom/` — The one adapter to the loom engine: bakes a plush into loom meshes, one list a pose, with crevice AO in the vertex colours, and maps its surfaces to loom materials. It also evaluates an articulated figure on a posed rig (`articulated/`; the standard figure's proportions, parts and sockets sit apart in `articulated/standard.rs`), samples idle life (`idle.rs`) and the gait by distance walked (`gait.rs`), blends poses (`blend.rs`) and plants feet on the ground the host answers (`footing.rs`). The host picks the character, activity, expression, outfit and tools
- `docs/architecture/plush-workspace/` — The workspace ADR and its slices

Private character recipes, app-specific scenes and their props live in each private app repository and load through `Plush::read`, `SceneSpec::from_json_str` and `Prop::read`.

## Sharing baked poses

Use `plush_loom::BakeCache::new(plush, settings, capacity)` for a small set of recurring poses.
Pass a resolved `Plush` or an `Arc<Plush>`. Keep a separate cache for each outfit and set of bake
settings. `get_or_bake(&pose)` shares the CPU meshes, material names and surfaces in an `Arc`.
The key ignores the pose label, view and squash, which do not affect baking. A miss bakes the
whole pose before evicting the least recently used entry. Capacity is measured in poses.
With zero capacity every call bakes afresh. The host owns GPU uploads and handles, and can keep
using a result after eviction or `clear()`. For continuously changing motion use the articulated rig.

## Verification

```bash
cargo test --workspace
./.gatekeeper/run check
```

## One-shot gestures

Use `plush_loom::Gesture::Strike.sample(&base, progress)` after composing the base pose and before
articulation. Strike, brace, aim, cast and recoil preserve the host's expression and foot placement.
Use `Gesture::Strike.peak()` to synchronize a visual cue. The host owns duration, timing and every gameplay outcome.
Progress outside the open unit interval, including invalid time, returns the original pose.

## Releases

Versions are semver git tags; consumers pin a tag.

- A breaking schema change bumps `schema_version` and the minor version, and ships the step from the
  version before; readers convert older files and refuse a newer `schema_version`.
- A fix that changes no schema or fixture value bumps the patch version.
- `Cargo.toml`'s `version` matches the tag.
