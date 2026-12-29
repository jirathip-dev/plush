# plush

Procedural SDF plush characters: the PlushSpec format, one Rust core, WGSL shader generation (`wgpu`), Animalese, and the `plush-loom` adapter with the `plush-sewn` toys beside it.

## Goals

- **The PlushSpec format**: versioned recipes, outfits, poses and scenes, with the maths reference and neutral conformance fixtures.
- **One Rust core** (`plushspec`): read, resolve, evaluate, rig, pose and gait, the only CPU reader.
- **The shader writer**: a plush's body as shader text and its uniform bytes, for any host's own GPU pass.
- **Animalese**: a plush's voice as notes, samples and mouth shapes.
- **The walker**: where a figure stands and its pose with the feet placed, on ground the host answers.
- **Public-ready, tagged releases**: consumers pin a semver tag.

## Non-goals

- No cast or real rooms: private characters and their rooms live in each app's own repository.
- No engine or mesher: the engine meshes and draws what the core samples. The one shared adapter to it is the `plush-loom` crate (the owner's 2026-12-14 decision), and the `plush-sewn` toys may use the engine beside it (the owner's 2026-12-24 decision); the core and the other crates never depend on the engine.
- No terrain or pathfinding: the host answers the ground, one point at a time.
- No speech recognition or text to speech: the format carries a neutral voice hint, the app speaks.

## Layout

- `spec/MATH.md` — Canonical SDF primitives, polynomial `smin`, units, axes, handedness, plush fleece lighting, and shared procedural gait math
- `spec/BODY.md` — The body language a recipe's body is written in
- `spec/schemas/` (also `schema/`) — JSON Schemas (Draft 2020-12) for `.plush.json`, `.outfit.json`, `.poses.json`, `.scene.json`, `.prop.json`, `.motion.json` and a single primitive
- `spec/fixtures/` (also `fixtures/`) — Neutral bipedal test plush, outfit, poses and studio scene; the `studio` sweep and a block as props, and a yard scene placing them; the old versions under `v2/` and `v1/`; `sdf-conformance-v1.json` (one spec per primitive with expected distances, `smin`, lighting with each term on and off, gait) `body-conformance-v2.json` (the blended character's and the block's expected distances at fixed points) and `walk-conformance-v2.json` (the walker's stances over a level floor, a ramp and a kerb, straight and turning sharply); `kernel-` and `rig-kernel-conformance-v1.json` and `walk-kernel-conformance-v2.json` (generic points of every formula, rig bone and walk step, worked out from the spec's text)
- `crates/plushspec/` — Zero-unsafe Rust crate
- `crates/plush-animalese/` — Pure-Rust procedural Animalese voice synthesis and visemes
- `crates/plush-wgsl/` — The WGSL a host joins its shader to: a plush's body as four functions over the shared helpers, the `PlushRig` struct and its bytes
- `crates/plush-loom/` — The one adapter to the loom engine: bakes a plush into loom meshes, one list a pose, with crevice AO in the vertex colours, and maps its surfaces to loom materials. It also evaluates an articulated figure on a posed rig (`articulated/`; the standard figure's proportions, parts and sockets sit apart in `articulated/standard.rs`), plays the neutral activities and expressions of the pose library (`expression.rs`), holds the face controls (`face.rs`), blends poses (`blend.rs`) and plants feet on the ground the host answers (`footing.rs`). Reactions (`reaction.rs`), conversation (`talk.rs`), timing marks (`marks.rs`), portraits (`portrait.rs`), equipment (`loadout.rs`, `gear.rs`), species (`articulated/species.rs`) and a quadruped (`articulated/quadruped.rs`) build on the same rig. The host picks the character, activity, expression, outfit and tools
- `crates/plush-sewn/` — Toys sewn as one skin with fitted clothes, drawn by the loom engine; the host's guide is `docs/sewn-toys.md`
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

## Activities, idle and gait

`activity_pose(activity, expression, phase)` plays a cycle of `spec/fixtures/neutral-poses.poses.json` (BODY.md §2):
change a pose there, not in Rust. A host plays its own library with `plushspec::cycle(&library, name, phase)`.
`overlay(&pose, &walking_pose(&gait, distance, weight), Idle::sample(seconds, phase))` lays the walk's swing, breath
and sway over any pose. `FootedWalker` joins the activities to `plushspec::walk::Walker`, which plants the feet.

## One-shot gestures

Use `plush_loom::Gesture::Strike.sample(&base, progress)` after composing the base pose and before
articulation. Strike, brace, aim, cast and recoil preserve the host's expression and foot placement.
Use `Gesture::Strike.peak()` to synchronize a visual cue. The host owns duration, timing and every gameplay outcome.
Progress outside the open unit interval, including invalid time, returns the original pose.

## Reactions and defeat

`plush_loom::Reaction` has `Dodge`, `Stagger`, `Knockdown`, `Downed`, `GetUp` and `Defeat`.
`reaction.sample(&shape, &base, progress)` takes the figure's `BodyShape` because it places the ankles
and the hips on the ground plane. Dodge, stagger and get up end at the caller's pose. Knockdown ends
in the downed hold that `Downed` loops with slow breath and that `GetUp` starts from. Defeat ends in a
seated slump: keep sampling at progress 1 to hold it. The ground is the plane at the figure's feet, so
on a slope the host tilts the figure. A pose that already lies returns unchanged. Fold the wings while
a figure is down, and hide or redraw its back layer: worn pieces do not lift the body.

## Conversation and faces

`plush_loom::Talk` has `Greet`, `Explain`, `Refuse`, `Agree`, `Plead`, `Laugh` and `Think`, layered over a
standing pose with `talk.sample(&base, progress)`. `talk.face(face, progress)` blends a `Face` into the
gesture's expression and back, and leaves its gaze and blinks to the host. Pass the face in the `Look` given to
`BodyShape::articulate` or `Sewn::palette`. Baked figures read the pose's `eyes` label, which switches at once.

A `Face` is a setting of the controls every figure shares: `gaze`, `blink`, `wide`, `squint`, `raise`, `knit`, `open` and
`smile`. All are 0 at rest, and all but `gaze` and `open` take each side alone (`Sides`). `Expression::face()` gives a
set face as such a setting, and `Face::toward` blends any two. `Gaze::at(point, &place)` looks at a point of the world
with both eyes, and `gaze.followed(&rig, &pose, amount)` turns the head after them: raise `amount` late and the eyes lead.
Reactions move the body alone and leave the face to the host. The part-based figure draws no gaze and no smile; a sewn
toy shows every control its face has (`docs/sewn-toys.md`).

## Timing marks

`Gesture::marks`, `Reaction::marks`, `walk_marks` and `Quadruped::marks` list a `Cue` (an impact, a
footfall or a release) with its normalized time. The host keeps the clock and asks
`marks_crossed(&marks, last, now)` each frame. A time before the last one means a loop wrapped. For a
walk the time is `gait_fraction(&gait, distance)`, or `quadruped.fraction(distance)`.

## Portraits

`Portrait::of(&shape, &pose, fov_y, aspect)` gives an eye, a target and a vertical field of view (radians) in the
figure's own space, fitted to the head, the ears and the shoulders. `portrait_pose(expression)` is a still
to frame, drawn with `expression.face()`.

## Equipment

A `Loadout` holds one `Gear` a `Layer`: head, chest, shoulders, back, belt and both hands. `wear`, `remove`
and `show` change it, and `loadout.parts(&shape, &pose)` gives the visible generated pieces, each with its
layer and a `Tone` for the host's palette. `Sockets::of(&shape, &pose)` gives the same transforms for a
host's own meshes; wear `Gear::Host` to keep such a layer's visibility in the loadout.

## Body shapes

`Species::Fox.shape()` gives a `BodyShape`: a rig and the pieces on its bones. All species share the
standard rig's joints, so one pose, gesture or walk fits them all. Its fields are public for a host's own
proportions: a `Lump` is a piece's centre on its bone and its full size, and a zero size draws nothing.
Paired head pieces give the right side. `shape.winged(size)` adds wings, opened by `Look::wing_spread` and
drawn as `PartSlot::Wing`. `Quadruped` is a four-legged rig, its joints and pieces measured from the body's
centre: `standing(idle)` and `walking(distance, weight, idle)` give a pose, and `articulate(&pose, &look)`
its pieces. At weight 1 a planted paw stays where it is as the host moves the figure by the same distance.

## Releases

Versions are semver git tags; consumers pin a tag.

- A breaking schema change bumps `schema_version` and the minor version, and ships the step from the
  version before; readers convert older files and refuse a newer `schema_version`.
- A fix that changes no schema or fixture value bumps the patch version.
- `Cargo.toml`'s `version` matches the tag.
