> **Amendment (2026-12-19 — Pure Rust + `wgpu`):** `plush-msl`, `plush-ffi`, and the Swift/Metal `PlushKit` (`Sources/`, `Tests/`, `Package.swift`, `ci/xcframework`) have been retired and removed (`a397b6812`). `plush` is now pure Rust + `wgpu` (`plushspec`, `plush-animalese`, `plush-loom`). On 2026-12-29 the WGSL writer crate, `wgsl-writer` below, was removed too (#138). On 2026-12-30 the recipe format went as well, with its body language, outfits, scenes, props, converter and baker (#139): a toy's body is described in one way now, a `plush-sewn` pattern (`docs/sewn-toys.md`).

# One plush workspace

## Summary

Decision: a new repo, plush, holds all of plush: five small Rust crates (core, shader writer, Metal step,
Animalese, Swift bindings) and one Swift package over a prebuilt framework; fresh history, no mesher. Files
move to schema 3 with every look written out, older ones converted; a gate holds each plush to its saved
picture. plush walks the figure and places its feet on ground that each app answers. A room is a scene file
and its props: plush ships a plain studio, the cast keeps the real ones. Slices: the owner makes the repo and
its fleet; then 22 pull requests (list below). Open questions: none.

## The files

- [adr.md](adr.md): the owner's decisions as given, the ten choices made here with their options, what
  follows, the hot files, the `arch.toml` lines.
- [shapes.md](shapes.md): the layout, who may use whom, the types, the shader text, the bindings, the states,
  schema 3 and its converter, the fixtures as tests, what comes in from plushspec and plush-kit, a release,
  the golden gate, the walk and the ground, scenes and props.

The first version of these docs put the workspace in plushspec and gave it a mesher. The owner's answer
(q5273) changed both, and said yes to the iOS Rust targets on the release host and to the three licences. The
second version refused version 2 files and had no pictures. The owner's answer (q5282) added the converter
and the golden renders: ADR choices 5 and 8, shapes §6, §7, §8 and §11, slices 2, 3, 19 and 20. The third
version left the walk in each app and the rooms in plush-kit's shader. The owner's answer (q5287) gave plush
the walk, with the ground asked of the host, and made a room a scene file with props: ADR choices 9 and 10,
shapes §12 and §13, slices 5, 6, 9, 15 and 16.

## How the callers read

### A Swift app

```swift
import PlushAnimalese
import PlushCore                                    // the Rust core, through the framework
import PlushMetal

let plush = try Plush(json: recipe).wearing(outfitJson: outfit)       // version 3, or 2 converted as it is read
let props = try propFiles.map { try Prop(json: $0) }                  // the lamp, the rug, the floor: recipes with no rig
let stage = try PlushStageState(plush: plush, scene: try scene(json: room), props: props, mood: .happy)
stage.poses = try poseLibrary(json: library)

PlushStageView(state: stage)                        // compiles the body and the props, bakes once, draws every frame

let voice = AnimaleseVoice(plush: plush)            // its pitch is the recipe's
voice.say("Hello!", mood: .happy)
stage.visemeProvider = { voice.viseme }
```

The recipe, the outfit, the scene, its props and the library are text from the cast package the app pins.
The stage's floor is level. An app whose ground is not answers for it, and plush places the feet:

```swift
final class Hills: Ground {                         // the protocol plush defines; the hills are the app's
    func at(x: Float, z: Float) -> GroundPoint { GroundPoint(height: height(x, z), slope: rise(x, z)) }
}
stage.ground = Hills()
```

The one app that talks keeps its own speech module and maps the hint itself:

```swift
let speaker = AppSpeech.voice(named: plush.info().voice.ttsVoice) ?? .standard
```

An app that draws the figure inside its own Metal world takes the text and the bytes instead of the stage:

```swift
let shader = try plush.shader()                     // .wgsl, .msl, .materials
let library = try device.makeLibrary(source: shader.msl + worldSource, options: nil)
let walker = Walker(plush: plush, at: start, heading: 0)
let stance = walker.step(dt: dt, towards: spot, pose: pose, feet: .placed, ground: world)   // the app's own ground
rigBuffer.contents().copyMemory(from: plush.rig(pose: stance.pose, channels: channels, place: stance.place))
```

or writes the same text at build time: `swift run plush-compile --plush p.json --target metal --out Body.metal`.

### Whoever keeps plush files

A version 2 file reads as it is. Its keeper rewrites it once, and a gate of theirs keeps it current:

```
plush-convert plushes/*.plush.json outfits/*.outfit.json     rewrites each file as version 3
plush-convert scenes/*.scene.json                            rewrites each scene as version 2
plush-convert --check plushes/*.plush.json props/*.prop.json exit 1, naming each file not at its current version
```

```rust
let now = plushspec::convert::plush(&old)?;         // now.json is version 3; now.from is what it was
```

### A Rust game's adapter

Only the game names both plush and its engine. Plush gives the shape as a function of a point; the engine's
generic baker (its own issue, #113 there) turns any such function into a mesh. The adapter is the closure
between them. The `engine::` names below stand for whatever the engine ends up calling them. The engine
builds the world: the adapter reads no scene file, and answers plush's one question about the ground.

```rust
use plushspec::{BodyChannels, Plush, PlushOutfit, pose_library};

let plush = Plush::read(&recipe)?.wearing(&PlushOutfit::from_json_str(&outfit)?)?;
let channels = BodyChannels::default();

for (name, pose) in &pose_library(&library)? {
    let skeleton = plush.skeleton(pose, [0.0, 0.0]);
    let mesh = engine::bake(plush.bounds(&skeleton), CELL, |p| {
        let hit = plush.sample(p, &skeleton, &channels)?;
        Ok(engine::FieldPoint { distance: hit.distance, colour: hit.surface.alb, material: hit.part })
    })?;
    drawn.insert(name.clone(), gpu.mesh(&mesh));
}

let material = engine::Material {
    wrap: plush.spec().proportions.wrap_diffuse,
    rim: plush.spec().proportions.rim_strength,
    ..engine::Material::default()
};
```

The walk is plush's, the ground the engine's:

```rust
use plushspec::walk::{Feet, Ground, GroundPoint, Walk, Walker};

struct Land<'a>(&'a engine::World);
impl Ground for Land<'_> {
    fn at(&self, x: f32, z: f32) -> GroundPoint {
        let here = self.0.surface(x, z);
        GroundPoint { height: here.height, slope: [here.rise_x, here.rise_z] }
    }
}

let mut walker = Walker::new(&plush, start, 0.0);
let stance = walker.step(dt, &Walk { towards: Some(goal), pose: &pose, feet: Feet::Placed }, &Land(&world));
let skeleton = plush.skeleton(&stance.pose, [0.0, 0.0]);        // then drawn at stance.place
```

A game that shades the body in a pass of its own joins its WGSL after plush's and fills the rig buffer:

```rust
let shader = wgsl_writer::shader(&plush);
let module = [shader.wgsl.as_str(), include_str!("settler.wgsl")].concat();     // calls plush_distance(p, rig)
queue.write_buffer(&rig, 0, &wgsl_writer::rig_bytes(&plush, &skeleton, &channels, &place));
```

The engine's baker will also take a WGSL module with one fixed signature. The adapter writes that wrapper
around `plush_distance`. If the signature leaves no room for a uniform, the posed rig has to be written into
the text as a constant: a small addition to `wgsl-writer`, filed when a game takes that path.

Its voice is the same notes and the same synth, fed to the game's own audio callback:

```rust
let voice = plush_animalese::Voice::of(plush.spec());
if let Some(note) = plush_animalese::note('a', PlushMood::Happy, &voice, None, jitter) {
    synth.play(&note);
}
synth.render(&mut frames);
```

## What a consumer gets for a plush

| | Rust | Swift |
|---|---|---|
| The recipe, read and checked | `Plush::read` | `Plush(json:)` |
| An older file as the current version | `convert::plush`, `convert::outfit`, `convert::scene`, `plush-convert` | `convertPlush(json:)`, `convertOutfit(json:)`, `convertScene(json:)` |
| Materials, palette, proportions, gait, rig marks | `plush.spec()`, `plush.materials()` | `plush.info()` |
| The skeleton in a pose, and the box around it | `plush.skeleton(&pose, look)`, `plush.bounds(&skeleton)` | `plush.skeleton(pose:look:)` |
| The SDF on the CPU: distance, part, surface | `plush.sample(p, &skeleton, &channels)` | `plush.sample(at:pose:channels:)` |
| The SDF as shader text | `wgsl_writer::shader(&plush).wgsl` | `plush.shader().wgsl` and `.msl` |
| The rig's uniform bytes for that text | `wgsl_writer::rig_bytes(…)` | `plush.rig(pose:channels:place:)` |
| A mesh | not plush's: the adapter gives `sample` to the engine's baker | the stage bakes its own, in Metal, inside `PlushMetal` |
| The walk: where the figure stands, and its pose with the feet placed | `Walker::step`, over the host's `Ground` | `Walker.step`, or the stage with `stage.ground` |
| A scene: camera, lights, walk spots, sky, placed props | `SceneSpec::from_json_str`; a game's engine builds its own world | `scene(json:)`, drawn by the stage |
| A prop: a body and a look | `Prop::read`, `prop.sample` | `Prop(json:)`, drawn by the stage |
| A scene's props as shader text, and their bytes | `wgsl_writer::props_shader`, `placed_bytes` | `propsShader(scene:props:)`, `placed(…)` |
| Animalese: voice, notes, samples, mouth shapes | `plush_animalese` | `AnimaleseVoice` |
| The speech voice hint | `plush.spec().voice.tts_voice` | `plush.info().voice.ttsVoice` |

The Metal text exists only on the Swift side: a Rust host's own GPU layer already turns WGSL into what it needs.

## The slices

**First, the owner:** make the forge repo `plush` (an initial commit on main, staging from it) and its fleet,
shaped like plushspec's, with the Mac needs and the Swift heavy commands of plush-kit's, with the
private-names list checked on every PR as the engine's fleet does it, and with `PLUSH_CAST`, the cast's git
address, set in its check command. The orchestrator then files the twenty-two issues below there, as one
serial group.

**This issue's own pull request** is these docs and nothing else. Once it has merged, plushspec's staging head
is the sha slice 1 imports, so the ADR travels with the files. Plushspec takes no pull request after that sha.

Twenty-two issues in plush, one PR each, in this order. Each leaves the gates green.

1. **The import.** Plushspec's tree at that sha, as plain files in one commit, without the Swift twin: no
   `Sources/PlushSpec/`, `Tests/PlushSpecTests/`, bundled spec copy, `docs/maths.md`, `Package.swift`, Swift
   gates or Swift pack. MATH.md, BODY.md, the README and the gate config are reworded to name no engine. The
   rules are rewritten (shapes §8). `arch.toml` gets the ADR's lines. The README opens with `## Goals` (the
   PlushSpec format, one Rust core, the shader writer, the Swift/Metal kit, Animalese, the walker;
   public-ready, tagged releases) and `## Non-goals` (no cast or real rooms, no engine or mesher, no terrain
   or pathfinding: the host answers the ground, no speech recognition or TTS), and the repo description
   matches. The PR body names the sha and shows the diff against it.
2. **Schema 3 and its step.** Plush and outfit version 3 with the looks in full, `tts_voice` and `gait.pace`;
   the version 2 steps; the reader converting as it reads; the `v2/` fixtures and the tests of shapes §7.
3. **The converter command.** `plush-convert`, with `--check`.
4. **The plush handle.** `Plush` in `plushspec`; the conformance tests go through it.
5. **The walk and the ground.** `plushspec::walk`: `Ground`, `Level`, `Walker`; `Placement` in the core; the
   foot placement in MATH.md §5; `walk-conformance-v2.json` and the tests of shapes §12.
6. **Scene 2 and the prop.** `prop.schema.json` and `Prop`; scene version 2 and its version 1 step;
   `plush-convert` takes scenes and checks props; the `studio`, block and yard fixtures; the core's tests of
   shapes §13.
7. **The WGSL helpers and the rig.** `wgsl-writer`: the helper functions, the `PlushRig` struct, `rig_bytes`,
   and the test that reads the struct's layout back through naga. naga arrives here, as a test dependency.
8. **The body writer.** `shader()`: the four functions and the part constants. Each fixture plush, bare and
   dressed, validates in naga; a core function with no WGSL fails.
9. **The prop writer.** `props_shader` and `placed_bytes`; each fixture scene validates in naga.
10. **The Metal step.** `plush-msl`. On a Mac its test compiles the result with the Metal compiler.
11. **Animalese in Rust.** `plush-animalese`, with its fixture written from plush-kit's Swift engine at the
    named sha.
12. **The bindings and the framework.** `plush-ffi`, the `Ground` protocol and the walker among it;
    `ci/xcframework`; a new `Package.swift` with `PlushCore`; the Swift fixture test and the Swift ramp of
    shapes §12; the Swift gates (`ci/xcframework && swift test`).
13. **PlushRig comes in.** Face anchors, face state, rig state, skin palette, on `PlushCore`'s types.
14. **PlushMetal comes in.** The stage, its Metal baker, the fur and face shaders calling the four generated
    functions under neutral names, and the Metal fixture test of shapes §8. It draws the figure standing, on
    the sky alone: plush-kit's rooms and its walk are not copied.
15. **The stage draws the scene.** The props through `props_shader`; the sky, the lights and the lens from
    the scene file; the figure's shadow on `shadowed` placements; the Metal test of shapes §13.
16. **The stage walks.** The core's walker under the stage's walk spots and taps; `stage.ground`.
17. **The CLIs and the techniques doc come in.** `plush-snapshot`; `plush-compile --target wgsl|metal`.
18. **PlushAnimalese comes in.** The audio output over the core's synth.
19. **The golden gate, on the fixtures.** `plush-snapshot golden`, `ci/golden`, its gate, the tolerance, and
    `spec/fixtures/golden/` with the neutral plush's pictures as plush-kit draws them at the named sha, and
    the yard's as plush first draws it.
20. **The golden gate, on the cast.** `ci/cast.pin`, the fetch, `--require-cast`, `ci/cast-pin`. The cast's
    first pictures and its rooms as props are there before it starts (below).
21. **The release flow.** Version 0.2.0, `ci/release`, `.drover/pipelines/tag.toml`, the README's release
    section. The two iOS Rust targets go on the release host first, by the owner's run card. Then the owner
    promotes staging to main and the pipeline tags v0.2.0.
22. **The function folder.** The hot-file change of the ADR.

Elsewhere, one issue each:

- **Plushspec's open issues:** the head fix (#100) merges before the import sha, or is filed again in plush.
  The viewer (#103) is filed again in plush, after slice 15.
- **The cast, before slice 20:** `golden/shots.json` and `golden/0.2/`, each picture drawn by plush-kit at
  bbe880e (shapes §11). Its files stay version 2 for now.
- **The cast, after slice 19 and before slice 20:** its three backdrops as prop files, `room`, `outdoor` and
  `studio`, each drawn by plush's `ci/golden` from a plush checkout until its shots match those pictures.
- **The cast**, after v0.2.0: its files rewritten by `plush-convert`, scenes too; pin v0.2.0; hand out text,
  or `PlushCore`'s `Plush`; a gate of its own: `plush-convert --check`, and its shots drawn with the pinned tag.
- **The app that talks**, after v0.2.0: take plush-kit's speech pipeline (WhisperKit, Kokoro, Apple Speech)
  into the app; map `tts_voice` to its voices; pin v0.2.0; drop the plushspec and plush-kit pins.
- **An app with a world of its own**, after v0.2.0: answer `Ground` from that world and step plush's walker;
  drop its own walk.
- **Each consumer's fleet:** the `plush` bump job and its `ci/plush-pin` (shapes §10); the owner applies it.
  **plush's own fleet:** the cast pin's job (shapes §11), the same way.
- **The engine:** nothing new. Its issue #113 already drops its plushspec pin and builds the generic baker.
- **A game:** the adapter above, when a game wants plushes.
- **The owner:** archive plushspec and plush-kit, still private, once the app pins v0.2.0.

## Where each acceptance line is answered

| The issue asks | Here |
|---|---|
| the ADR, the decisions as given | adr.md: "Given" records them, the owner's later answer included; "Decided here" adds only what they left open |
| the layout, the boundaries, the bans | shapes §1 and §2; adr.md "The `arch.toml` lines" |
| the API for both consumers, with their usage | "How the callers read" and the table above; shapes §3 to §5 |
| the migration from plush-kit, the fixtures, the rename | shapes §9, §8, §7 |
| the release flow | shapes §10 and its statechart in §6 |
| the follow-up issues, in order | "The slices" |
| the converter in place of refusal (q5282) | adr.md choice 5; shapes §7, the first chart of §6; slices 2 and 3 |
| the golden renders (q5282) | adr.md choice 8; shapes §11, the third chart of §6; slices 19 and 20 |
| the walk and the ground query (q5287) | adr.md choice 9; shapes §12, the fourth chart of §6; slices 2, 5, 12 and 16 |
| the scene file and the prop (q5287) | adr.md choice 10; shapes §13 and §4; slices 6, 9 and 15 |

## What was run

In scratch folders outside the repo, on the main host, with naga 31.0.1 (`wgsl-in`, `msl-out`), Xcode 27.2 and
Swift 6.4:

- **A library with no entry point.** A WGSL text shaped like shapes §4 (a rig struct with matrix and vec4
  arrays, helpers, `plush_distance`, `plush_surface`, part constants) parsed, validated and came out as Metal
  source with every function under its own name.
- **The rig as a parameter.** `plush_distance(p, rig)` validated, and so did a fragment function asking two
  rigs of one uniform. The Metal text reads `PlushHit plush_distance(metal::float3 p, PlushRig plush_rig)`.
- **The rig as a pointer** (`ptr<uniform, PlushRig>`): refused, `InvalidArgumentPointerSpace`.
- **The rig as a bound uniform** (option 2A): naga writes it as a trailing `constant PlushRig&` parameter in the
  Metal text, so a Metal caller's line is the same either way.
- **The seam.** That Metal text, then a hand-written fragment function and compute kernel calling
  `plush_distance` with a rig inside a larger uniform and a second rig, and reading a rig field:
  `xcrun metal -c`, exit 0.
- **Sizes.** A release build (`opt-level = "s"`, LTO) of a static library holding naga's two halves: 34.1 MB,
  6.0 MB after `strip -S`, 1.5 MB gzipped. An executable linking the same code: 1.6 MB.
- **The tag.** A package whose `main` ignores the framework, with `v0.2.0` on a commit no branch holds that adds
  it, cloned bare. A second package pinning `exact: "0.2.0"` by a `file://` git URL resolved it, built against
  the framework and ran (`answer 42`).
- **The dependency trees**, resolved without building: naga adds 33 packages, uniffi 0.33.0 adds 80 (86 with
  its bindings generator); the licences and the `syn` duplicate are in the ADR's consequences.
- **The newer plush-kit sha.** `git diff --name-status 36a9902 bbe880e` in plush-kit: 11 files changed, none
  added, removed or renamed, so the table in shapes §9 holds at the new sha.
- **What the cast leans on today.** A script over the cast's staging head: its three plushes and one outfit
  are all version 2, none version 1. Each plush has no `shoe_accent`, 4 of 5 spaces and 4 marks without a
  `scale`, and no material with all six base fields; the outfit's one material lacks one. No `base` reads a
  field it has not set. The neutral fixtures lean on the same defaults. So the step of shapes §7 changes every
  file, and its table lists what it has to write.
- **One commit of the cast, by sha.** In an empty scratch repository, `git fetch --depth 1 <the cast's forge
  path> <an older staging sha>`, exit 0; the checkout is that sha and holds one commit. `ci/golden` can fetch
  its pin this way.
- **What plush-kit reads of a scene.** `git grep` over its sources at bbe880e: the backdrop's name, the
  camera's target, distance and height, and the waypoints. The key light, the fill, the lamp and the focal
  length (2.45) are numbers in `sceneLighting` and the backdrop pass; the three rooms are `mapRoom`,
  `mapCamp` and `mapStudio`. No pipeline uses `plushFragment`.
- **plush-kit's walk.** No file under its `Sources/` holds the word `gait`. The walk is
  `PlushMetalRenderer+Motion.swift`: a leg swing of 24 degrees, 0.62 a second, on a floor at 0.015.
- **The props' text.** A WGSL text shaped like shapes §4's second block (a sweep without an edge, a block
  placed twice inside its bound, `plush_props_distance` and `plush_props_surface` over an array of
  placements) validated in naga 31.0.1 and came out as Metal source. Joined with a hand-written fragment
  function calling both with the array inside a larger uniform: `xcrun metal -c`, exit 0. `set` is a reserved
  word in WGSL, so a placement is `PlushPlaced`.
- **Today's checks** with these docs in the tree: `drover arch-check`, 99 files, 0 violations;
  `drover hotspots plushspec`, none.

Not run: a UniFFI build, and with it a Swift type answering the `Ground` trait; an iOS slice (the host has
only the macOS Rust target); the frame time of the rig passed by value against by reference; one shot drawn
twice on one host and on two, which sets the golden gate's tolerance (plush-kit's snapshot tool was not built
here); a room of the cast written as props and drawn against its picture. Each is the first step of its slice
(12, 21, 14, 19, and the cast's own issue).
