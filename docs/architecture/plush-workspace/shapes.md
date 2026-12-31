> **Amendment (2026-12-19 — Pure Rust + `wgpu`):** `plush-msl`, `plush-ffi`, and the Swift/Metal `PlushKit` (`Sources/`, `Tests/`, `Package.swift`, `ci/xcframework`) have been retired and removed (`a397b6812`). `plush` is now pure Rust + `wgpu` (`plushspec`, `plush-animalese`, `plush-loom`). On 2026-12-29 the WGSL writer crate, `wgsl-writer` below, was removed too (#138). On 2026-12-30 the recipe format went as well, with its body language, outfits, scenes, props, converter and baker (#139): a toy's body is described in one way now, a `plush-sewn` pattern (`docs/sewn-toys.md`).

# Shapes: layout, boundaries, types, states, format, migration, release, golden renders, the walk, scenes and props

## 1. The layout

The new repo, plush:

```
Cargo.toml                   the workspace; its version is the release version
Package.swift                the Swift package (SwiftPM reads it at the repo root)
spec/                        BODY.md, MATH.md, schemas/, fixtures/: the one copy
  fixtures/v2/  fixtures/v1/ the neutral plush and outfit, and the neutral scene, as the old versions wrote them
  fixtures/golden/           shots.json and the neutral plush's reference pictures
crates/
  plushspec/                 format and core: read, convert, resolve, evaluate, rig, poses, gait, walk, scenes, props
    src/convert/             one file a kind and version step
    src/bin/plush-convert.rs the converter as a command
  wgsl-writer/               a plush's body and a scene's props to WGSL, the shared helpers, the uniform bytes
  plush-msl/                 WGSL to Metal source, through naga
  plush-animalese/           voice to notes, notes to samples and mouth shapes
  plush-ffi/                 UniFFI: the one crate Swift links
Sources/
  PlushCore/                 the generated bindings and simd conveniences, over PlushCoreFFI.xcframework
  PlushRig/                  face anchors, face state, rig state, skin palette (no Metal)
  PlushMetal/                stage view, baker, fur, face, snapshotter
  PlushAnimalese/            audio output for the core's synth
  PlushCompileCLI/  PlushSnapshotCLI/
Tests/PlushTests/
ci/xcframework               builds the framework and the bindings (the host's slice; every slice with --release)
ci/release                   makes the release commit and its tag
ci/golden                    draws each shot and compares it with its reference picture
ci/cast.pin                  the sha of the cast commit the golden gate draws: one line, no name
.drover/pipelines/tag.toml   runs both when main moves
```

The core crate keeps the name of the format it reads, `plushspec`; its sources come in unchanged. There is no
mesher crate: the engine's generic baker meshes what `Plush::sample` describes.

## 2. Who may use whom

| Module | May use | Never |
|---|---|---|
| `plushspec` | serde, serde_json | any other plush crate, naga, uniffi |
| `wgsl-writer` | `plushspec` | naga outside its tests, uniffi |
| `plush-msl` | naga | every plush crate: it takes text and gives text |
| `plush-animalese` | `plushspec` | an audio device |
| `plush-ffi` | all four, uniffi | |
| `plush-convert` (the core's one binary) | `plushspec::convert`, files named on its command line | anything else |
| `ci/golden` | the built `plush-snapshot`, git, a scratch checkout of the cast | a write outside its output folder; the cast's address or names in the repo |
| Swift `PlushCore` | the framework | Metal, AVFoundation, SwiftUI |
| Swift `PlushRig` | `PlushCore`, simd | Metal, AVFoundation |
| Swift `PlushMetal` | `PlushCore`, `PlushRig`, Metal, SwiftUI | AVFoundation, `PlushAnimalese` |
| Swift `PlushAnimalese` | `PlushCore`, AVFAudio | Metal |
| all of it | | an engine, a GPU device opened from Rust, the cast, a speech-to-text or text-to-speech library, the terrain (only `Ground::at`), a room of its own |

A Rust game depends on `plushspec` and whichever of `wgsl-writer` and `plush-animalese` it uses. It never
builds naga or uniffi through plush. `adr.md` ends with the `arch.toml` lines that enforce the table.

## 3. Rust types

What exists today stays (`PlushSpec`, `PlushOutfit`, `PlushRigPose`, `PlushRigSkeleton`, `BodyChannels`,
`BodySample`, `Surface`, `ResolvedBody`, `sample_gait`, `pose_library`, `blend`). New, with the walk's types
in §12 and the scene's and the prop's in §13:

```rust
// plushspec: the handle both kinds of consumer start from
pub struct Plush { /* the recipe and its resolved body */ }

impl Plush {
    pub fn read(json: &str) -> Result<Self, PlushSpecError>;              // version, convert, decode, resolve
    pub fn wearing(&self, outfit: &PlushOutfit) -> Result<Self, PlushSpecError>;
    pub fn spec(&self) -> &PlushSpec;                                      // palette, proportions, voice, gait, rig
    pub fn body(&self) -> &ResolvedBody;
    pub fn materials(&self) -> &[String];
    pub fn skeleton(&self, pose: &PlushRigPose, look: [f32; 2]) -> PlushRigSkeleton;
    pub fn bounds(&self, skeleton: &PlushRigSkeleton) -> [[f32; 3]; 2];    // the box a mesher walks: low, high
    pub fn sample(&self, p: [f32; 3], skeleton: &PlushRigSkeleton, channels: &BodyChannels)
        -> Result<BodySample, BodyError>;
}

pub struct PlushVoiceProfile { pub animalese_pitch_hz: f64, pub tts_voice: Option<String> }

// plushspec::convert: a file of any version from OLDEST_CONVERTED up, as the current version
pub const OLDEST_CONVERTED: u32 = 2;
pub struct Converted { pub json: String, pub from: u32 }                   // from 3: nothing was changed
pub fn plush(json: &str) -> Result<Converted, PlushSpecError>;
pub fn outfit(json: &str) -> Result<Converted, PlushSpecError>;

pub enum PlushSpecError { /* as today, and: */ LookNotWritten { what: String } }   // "material `shoe`: `emit`"

pub struct Placement { pub world: Frame, pub squash: f32 }                 // where the figure stands: the host's, or the walker's

// wgsl-writer
pub struct Shader { pub wgsl: String, pub materials: Vec<String> }
pub const RIG_BYTES: usize;
pub fn shader(plush: &Plush) -> Shader;
pub fn rig_bytes(plush: &Plush, skeleton: &PlushRigSkeleton, channels: &BodyChannels, place: &Placement)
    -> [u8; RIG_BYTES];

// plush-msl
pub fn metal(wgsl: &str) -> Result<String, MetalError>;                    // naga's message when the text is not valid

// plush-animalese
pub struct Voice { pub pitch_hz: f32 }                                     // Voice::of(&PlushSpec)
pub struct Viseme { pub open: f32, pub round: f32, pub smile: f32 }
pub enum Tone { Voiced, Chime }
pub struct Note {
    pub tone: Tone, pub start_hz: f32, pub end_hz: f32, pub formants_hz: [f32; 2],
    pub seconds: f32, pub gain: f32, pub mouth: Viseme,
}
pub fn note(letter: char, mood: PlushMood, voice: &Voice, ending: Option<char>, jitter: f32) -> Option<Note>;
pub struct Synth { /* phases, envelope, the note being played */ }
impl Synth {
    pub fn new(sample_rate: f32) -> Self;
    pub fn play(&mut self, note: &Note);
    pub fn render(&mut self, out: &mut [f32]);
    pub fn viseme(&self) -> Viseme;
}
pub fn viseme_of(samples: &[f32], sample_rate: f32) -> Viseme;             // a mouth from any speech the host plays
```

`jitter` is the caller's random number in 0 to 1, so the core stays deterministic and its tests exact.
`bounds` is the box around the bound points BODY.md already defines (the rig's bound marks in that pose and
the body's extra points). With the mesher outside plush, the adapter needs it to tell the engine's baker where
to look; any margin is the adapter's.

## 4. The shader text

`wgsl_writer::shader` gives one WGSL text: the helpers, then the plush's own functions. The host joins its own
WGSL after it. No binding is declared: the rig is a parameter, so one pass can ask about a rest rig and a posed
rig, and every binding is the host's.

```wgsl
struct PlushRig { /* matrices and vec4s only, RIG_BYTES long; rig_bytes() fills it */ }
struct PlushHit { distance: f32, part: i32, fur: f32 }
struct PlushSurface { alb: vec3<f32>, spec: f32, gloss: f32, wrap: f32, sheen: f32, emit: vec3<f32> }

const PLUSH_PART_SKIN: i32 = 0;                                            // one a material, in the recipe's order
const PLUSH_PART_EYE: i32 = 1;

fn plush_distance(p: vec3<f32>, rig: PlushRig) -> PlushHit                 // the whole figure
fn plush_coarse(p: vec3<f32>, rig: PlushRig) -> PlushHit                   // without the fleece pile: meshing, shadows
fn plush_skin(p: vec3<f32>, rig: PlushRig) -> PlushHit                     // the first material alone, coarse
fn plush_surface(p: vec3<f32>, part: i32, rig: PlushRig) -> PlushSurface   // the paint (BODY.md §4)
```

`plush_msl::metal` turns that text into Metal source with the same names: `plush_distance(p, rig)` reads the
same in both. The kit's own Metal shaders (fur shells, face, backdrop) stay hand-written and call these four;
a test builds the joined library on a Mac. naga wraps a fixed array in a struct (`rig.leg.inner[0]`), so
hand-written Metal reads a rig field through a generated helper, not by its layout.
The rig struct is written once, in `wgsl-writer`; a test reads its size and offsets back through naga and
compares them with `rig_bytes`, so Swift never mirrors a GPU struct by hand again.

A scene's props (§13) are a second text, `wgsl_writer::props_shader`, joined after the first:

```wgsl
struct PlushPlaced { to_prop: mat4x4<f32>, bound: vec4<f32>, knobs: vec4<f32> }   // one placement; placed_bytes() fills it
struct PlushProps { placed: array<PlushPlaced, 3> }                               // one a placement, in the scene's order
const PLUSH_PART_SKY: i32 = -2;                                                   // a part of the material `sky`

fn plush_props_distance(p: vec3<f32>, props: PlushProps) -> PlushHit              // the nearest prop; one outside its bound is skipped
fn plush_props_surface(p: vec3<f32>, part: i32, props: PlushProps) -> PlushSurface
```

`part` numbers one placement's material; `Shader.materials` lists them in that order. The text is written for
one scene's list of placements, so a new scene is a new library, as a new plush is.

## 5. What crosses to Swift

All of UniFFI is in `plush-ffi`. Opaque handles hold the core's values; flat records carry the rest and convert
to and from the core's types in one file.

```rust
#[derive(uniffi::Object)]
pub struct Plush(plushspec::Plush);

#[uniffi::export]
impl Plush {
    #[uniffi::constructor]
    pub fn read(json: String) -> Result<Arc<Self>, PlushError>;
    pub fn wearing(&self, outfit_json: String) -> Result<Arc<Self>, PlushError>;
    pub fn info(&self) -> PlushInfo;                    // id, names, palette, proportions, gait, voice, materials, marks
    pub fn skeleton(&self, pose: Pose, look: Vec2) -> Skeleton;
    pub fn sample(&self, at: Vec3, pose: Pose, channels: Channels) -> Result<Sample, PlushError>;
    pub fn shader(&self) -> Result<Shader, PlushError>; // wgsl, msl, materials
    pub fn rig(&self, pose: Pose, channels: Channels, place: Placement) -> Vec<u8>;
}

#[uniffi::export] pub fn pose_library(json: String) -> Result<HashMap<String, Pose>, PlushError>;
#[uniffi::export] pub fn blend(a: Pose, b: Pose, t: f32) -> Pose;
#[uniffi::export] pub fn gait_pose(gait: Gait, phase: f32, speed: f32) -> GaitPose;
#[uniffi::export] pub fn scene(json: String) -> Result<Scene, PlushError>;       // version 2, or 1 converted
#[uniffi::export] pub fn props_shader(scene: Scene, props: Vec<Arc<Prop>>) -> Result<Shader, PlushError>;
#[uniffi::export] pub fn placed(scene: Scene, props: Vec<Arc<Prop>>, time_of_day: f32) -> Result<Vec<u8>, PlushError>;
#[uniffi::export] pub fn convert_plush(json: String) -> Result<String, PlushError>;
#[uniffi::export] pub fn convert_outfit(json: String) -> Result<String, PlushError>;
#[uniffi::export] pub fn convert_scene(json: String) -> Result<String, PlushError>;
#[uniffi::export] pub fn animalese_note(letter: String, mood: Mood, voice: Voice, ending: Option<String>, jitter: f32)
    -> Option<Note>;

#[derive(uniffi::Object)]
pub struct Synth(Mutex<plush_animalese::Synth>);        // play, render(frames) -> Vec<f32>, viseme

#[derive(uniffi::Object)]
pub struct Prop(plushspec::Prop);                       // read(json), id, materials, sample(at, time_of_day)

#[uniffi::export(with_foreign)]
pub trait Ground: Send + Sync { fn at(&self, x: f32, z: f32) -> GroundPoint; }   // Swift gets it as a protocol
#[uniffi::export] pub fn level(height: f32) -> Arc<dyn Ground>;

#[derive(uniffi::Object)]
pub struct Walker(Mutex<plushspec::walk::Walker>);      // new(plush, at, heading); step(dt, towards, pose, feet, ground) -> Stance

#[derive(uniffi::Error)]
pub enum PlushError { UnsupportedSchemaVersion { found: u32 }, Json { why: String }, Look { what: String },
                      Body { why: String }, Shader { why: String }, PropMissing { id: String } }
```

`Sources/PlushCore` adds only conversions (`Vec3` to `SIMD3<Float>`, a frame to `simd_float4x4`). No maths.

## 6. States

A plush in an app, from file to frame:

```mermaid
stateDiagram-v2
    [*] --> Versioned: Plush(json): only the version is read
    Versioned --> Refused: newer than this reader, or older than its oldest step
    Versioned --> Current: version 3
    Versioned --> Current: version 2: converted in memory, a step a version
    Current --> Refused: bad JSON, a look not written out, or the body does not type-check
    Read --> Refused: the scene names a prop the app did not hand over
    Current --> Read: decoded and resolved
    Read --> Dressed: wearing(outfit), a new Plush; the outfit is read the same way
    Read --> Compiled: shader() and the scene's props_shader(), then the kit builds its Metal library
    Dressed --> Compiled
    Compiled --> Baked: the rest-pose mesh, once
    Baked --> Drawn: each frame: pose, rig bytes, draw
    Drawn --> Drawn
    Drawn --> Compiled: the app swaps the plush, its outfit or the scene
```

A release:

```mermaid
stateDiagram-v2
    [*] --> Staging: pull requests merge
    Staging --> Main: the owner promotes staging to main
    Main --> Done: the tag for Cargo.toml's version exists already
    Main --> Built: the version is new: every slice built, the Swift tests and the golden gate, cast included, pass on it
    Built --> Main: a build, a test or a picture fails: nothing is tagged, the run is red
    Built --> Tagged: release commit made, tag pushed
    Tagged --> Bumping: each consumer's daily job reads pinned and latest
    Bumping --> Done: the consumer's update PR lands
```

A pull request against the reference pictures (§11):

```mermaid
stateDiagram-v2
    [*] --> Same: every shot matches its picture: green
    [*] --> Changed: a shot differs: red, the log names it
    Changed --> Same: not meant: the change is fixed
    Changed --> Proposed: meant: the PR moves the minor version; its lane ends blocked, the card lists the shots
    Proposed --> Changed: the owner says no
    Proposed --> Approved: the owner says yes: the new pictures land under the new version, the cast's by a PR there
    Approved --> Same: the PR names the cast's new commit in ci/cast.pin: green only if the pictures are what it draws
    Same --> [*]: merged; the next promotion tags the version that carries the look
```

A walker (§12). A planted foot keeps its point on the ground; `step` is the only event:

```mermaid
stateDiagram-v2
    [*] --> Standing: Walker(plush, at, heading)
    Standing --> Walking: a spot more than 3 cm away
    Walking --> Standing: within 3 cm, or the spot is taken away: the lifted foot lands, the pace eases to 0
    state Standing {
        [*] --> BothPlanted: each foot on the ground asked under it
    }
    state Walking {
        [*] --> LeftPlanted
        LeftPlanted --> RightPlanted: the right foot lands where the ground was asked, the left lifts
        RightPlanted --> LeftPlanted: the left foot lands, the right lifts
    }
```

## 7. The format: schema 3 and its converter

Plush and outfit files move to version 3 together, as they share one version today. A prop is born at 3 with
them: the three kinds that carry a body share one number. Scenes move from 1 to 2 (§13). Pose libraries carry
no version and do not change.

**Looks in full.** In a version 3 file an absent key never stands for a number or a colour the reader picks.
An absent key can still mean "none": no condition, no rule, no extra point, no voice hint.

| In version 2, absent meant | In version 3 | The step writes |
|---|---|---|
| `palette.shoe_accent`: the upper's colour | required in a plush | `shoe_upper`'s value |
| a space's or a mark's `scale`: 1 | required | 1 |
| a plush part's `layer`: 10 times its index | required in a plush; in an outfit, absent still means last | that number |
| a material with no `paint`, or a `base` short of its six fields: `alb` 0.5, `spec` 0, `gloss` 8, `wrap` 0, `sheen` 0, `emit` 0 | every material a file lists has a `base` that sets all six | the missing fields, as those values |
| `voice.default_tts_voice` | `voice.tts_voice`, optional | the same value under the new key |
| the walking speed: 0.62 m/s, a number in plush-kit's renderer | `gait.pace`, required | 0.62 |

```diff
-  "schema_version": 2,
+  "schema_version": 3,
-  "voice": { "animalese_pitch_hz": 320.0, "default_tts_voice": "neutral_test" },
+  "voice": { "animalese_pitch_hz": 320.0, "tts_voice": "neutral_test" },
-  "spaces": { "b": { "bone": "hips" } },
+  "spaces": { "b": { "bone": "hips", "scale": 1.0 } },
-  "paint": { "skin": { "base": { "alb": "lin(palette.fur)", "wrap": "0.4", "sheen": "0.3" } } }
+  "paint": { "skin": { "base": { "alb": "lin(palette.fur)", "spec": "0.0", "gloss": "8.0", "wrap": "0.4",
+                                 "sheen": "0.3", "emit": "vec3(0.0, 0.0, 0.0)" } } }
```

- With every base complete, BODY.md's starting surface is never drawn. A `base` expression may read a surface
  field only after the base has set it, in §4's order; no fixture or cast file does otherwise today.
- A material an outfit lists is the outfit's own, with its full base. `wearing` refuses an outfit that lists
  one the plush already has; version 2 shared it silently. An outfit may still set single `base` fields of a
  plush's material, which the plush wrote in full.
- `tts_voice` is a hint: the name of a voice in whatever speech engine the host has. plush never reads it; a
  host that does not know the name uses its own default.
- What the renderer decides itself (the fur shells, the lighting) is in no file. The reference pictures hold
  it (§11).

**The reader** takes the version before anything else. Version 3 is decoded. Version 2 goes through the step
in memory, then is decoded the same way. A version above 3, or below `OLDEST_CONVERTED`, is
`UnsupportedSchemaVersion`. A version 3 file with a look left out is `LookNotWritten`, naming the key.

**The converter** is one function a version step, from a JSON tree to a JSON tree, in
`crates/plushspec/src/convert/` (`plush_v2.rs`, `outfit_v2.rs`, `scene_v1.rs`). It holds version 2's defaults for good; the
types and the evaluator hold none. Schema 4 adds `plush_v3.rs` and edits no older step. The command is the same
call over files, their kind read from the name (`.plush.json`, `.outfit.json`, `.scene.json`; a `.prop.json`
is only checked):

```
plush-convert plushes/*.plush.json outfits/*.outfit.json     rewrites each file as version 3
plush-convert --check plushes/*.plush.json                   exit 1, naming each file not at version 3
```

It writes a file in one fixed form (keys in the schema's order), so the first run is one large diff and a
second run changes nothing. A key the schema does not know stops it, by name: it never drops one. The reader
stays lenient about such keys.

**The tests**, all through `Plush::read`, `convert` and the built command:

- each `spec/fixtures/v2/` file, converted, equals its version 3 fixture; converted again, it is unchanged;
- read as it is, the version 2 neutral plush, bare and dressed, gives the body fixture's samples to 1e-5;
- version 4 and version 1 are refused by number; version 3 without `tts_voice` reads;
- version 3 with a look left out (no `shoe_accent`, a material short of `emit`, a space without `scale`) is
  refused naming it; an outfit listing a material its plush has is refused by `wearing`;
- for every version from `OLDEST_CONVERTED` up to the current one, a fixture folder and a step exist: a
  version constant moved without its converter fails here;
- `plush-convert --check` exits 1 on the version 2 fixtures and 0 on the version 3 ones.

Rule 3 becomes: a breaking schema change bumps `schema_version` and ships the step from the version before in
the same PR; a reader converts older files and refuses only newer ones.

## 8. The fixtures become the core's tests

| Fixture | Today | After |
|---|---|---|
| `sdf-conformance-v1.json` | Swift and Rust, each to 1e-5 | the Rust core's test, as now; the only CPU reader |
| `body-conformance-v2.json` | Swift and Rust, each to 1e-5 | the core to 1e-5; and the shader path: a `PlushMetal` test runs the compiled body in a Metal compute kernel at the fixture's points and wants the same winning part and the distance within the fixture's `noise_tolerance` |
| the neutral plush, outfit, poses, scene | decoded by both readers | the plush and outfit rewritten as version 3; decoded by the core; each plush, bare and dressed, written to WGSL and validated by naga with no GPU; read through the bindings in a Swift test that checks samples against the body fixture |
| `v2/` neutral plush and outfit (new) | | the files as they are at the import sha: the converter's tests (§7) |
| `golden/` (new) | | `shots.json` and the neutral plush's pictures, bare and dressed, drawn once by plush-kit at the named sha, in a plush-kit checkout; the golden gate compares every PR's drawing with them (§11) |
| `walk-conformance-v2.json` (new) | | the neutral plush walked straight and through a sharp turn over a level floor, a ramp and a kerb, each ground a formula the test writes out: the stance every tenth step to 1e-5, written once by the core (§12) |
| `studio.prop.json`, `neutral-block.prop.json`, `neutral-yard.scene.json`, `v1/neutral-scene.scene.json` (new) | | the sweep the studio shots stand on; a block, and a scene that places it twice; the old scene for its step (§13) |
| `animalese-conformance-v1.json` (new) | | the notes for a fixed text, mood and voice and the synth's first samples, written once by plush-kit's Swift engine at the named sha, in a plush-kit checkout; only the fixture comes into plush |

Rule 2 becomes: every formula in MATH.md matches the fixtures in the Rust core to 1e-5, and the compiled
shader matches the body fixture on Metal. Rule 4 (two spec copies kept equal) goes with the second copy.
plush's rules file starts from plushspec's with those two changes. Slice 2 rewrites rule 3 as §7's. Slice 19
adds one: never edit a reference picture of a tagged version; a changed look is a new minor version
(enforcer: the golden gate).

## 9. What comes into plush, from where, and what never does

plush starts with fresh history. Files are copied as plain files at a named sha, never as a subtree or a
merge: the old histories carry names that must not go public. Each PR body names the sha it copied from.

**From plushspec**, at its staging head once this issue's docs have merged (slice 1, one commit):

| In plushspec | In plush | |
|---|---|---|
| `spec/`, `crates/plushspec/`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `LICENSE`, the `fixtures` and `schema` links | the same paths | unchanged |
| `.drover/`, `.gatekeeper/`, `.github/`, `ci/`, `README.md` | the same paths | reworded to name no engine; the Swift gates and pack out until slice 12; the rules and `arch.toml` as the ADR says |
| `docs/architecture/plush-workspace/` | the same path | this ADR |
| `Sources/PlushSpec/` (23 files), `Tests/PlushSpecTests/`, the bundled spec copy, `docs/maths.md`, `Package.swift` | not copied | the Swift twin; `PlushCatalog`'s folder scans are not replaced: a caller reads its own files and hands the text to `Plush(json:)` |

**From plush-kit**, at its staging head, bbe880e (slices 11, 13, 14, 17 and 18, each copying only its own
rows). Its fleet is paused, so the head should not move; if it has when slice 11 starts, slice 11 names the
new head and the later slices use the same one.

| In plush-kit | In plush | |
|---|---|---|
| `PlushRig/PlushBodyCompiler*.swift` (3) | not copied | `wgsl-writer` writes the body |
| `PlushRig/PlushKitShader*.swift` (3) | not copied | its helpers are written once more, as WGSL, in `wgsl-writer` |
| `PlushRig/PlushRig.swift`, `PlushRigUniforms.swift` | not copied | `rig_bytes`; the look becomes `Channels` and `Placement` |
| `PlushRig/` face anchors, face state, rig state, skin rig | `Sources/PlushRig/` | on `PlushCore`'s types |
| `PlushMetal/` (18 files, its Metal mesh baker among them) | `Sources/PlushMetal/` | its shader strings call the four generated functions; every shader name with the first character's prefix becomes `plush_…` |
| in `PlushMetal/`: the three rooms and their paint (`PlushShaderScene+Part1`, `backdropMaterial`), the lights' numbers (`sceneLighting`), and `plushFragment`, which no pipeline uses | not copied | the scene file and its props (§13); slice 14 draws the sky alone, slice 15 the scene |
| in `PlushMetal/`: the walk in `PlushMetalRenderer+Motion` (the leg swing, the pace, the floor's height) | not copied | the core's walker (§12), from slice 16; the blink, ears, wave and the choice of a walk spot come in as they are |
| `PlushVoice/AnimaleseEngine.swift` | split | the notes and the synth are written in `plush-animalese`; the audio output goes to `Sources/PlushAnimalese/` |
| `PlushVoice/VoiceViseme.swift` | `plush-animalese` | one mouth type for the face and the voice |
| `PlushVoice/VoicePipeline*`, `VADState`, `VoiceAudioBridge`, `VoiceResampler`, `VoiceTypes` | not copied | the talking app takes them from plush-kit, with WhisperKit, Kokoro and Apple Speech |
| the two CLIs | `Sources/` | `plush-compile` gains `--target wgsl\|metal` |
| the tests | `Tests/PlushTests/` | on the neutral fixtures; the kit's inline test recipe is not copied |
| `docs/techniques.md` | `docs/techniques.md` | |
| `Package.swift`, `Package.resolved`, its gate config | not copied | slice 12 writes plush's own: no package dependency at all |

**The old repos.** plushspec takes no PR after the import sha. Both stay private and keep serving the shas
their consumers pin today. The owner archives them once the app that talks pins a plush tag.

## 10. A release

**The version** is `Cargo.toml`'s `[workspace.package] version`, changed by a normal PR. Before 1.0 a schema
bump, a breaking API change or a changed look moves the minor number; a fix moves the patch number.

**The artefact** is `PlushCoreFFI.xcframework` (three slices, arm64: macOS, iOS, the iOS simulator; each a static
library with its header and module map, debug symbols stripped) and the generated
`Sources/PlushCore/Generated/plush_ffi.swift`. Both are ignored by git on staging and main, where
`ci/xcframework` builds them. The release host has the two iOS Rust targets for this (the owner's yes, as a
run card before the release slice). `Package.swift` is the same file everywhere:

```swift
.binaryTarget(name: "PlushCoreFFI", path: "PlushCoreFFI.xcframework"),
.target(name: "PlushCore", dependencies: ["PlushCoreFFI"]),
```

**The tag** `v<version>` points at a release commit: main's head plus those two artefacts, added by `ci/release`.
The commit is on no branch. SwiftPM and cargo fetch it through git from any copy of the repo: the local forge
or a mirror. Nothing is hosted and no checksum is kept anywhere else.

**The pipeline**, `.drover/pipelines/tag.toml`, `on = ["merge"]`, `branch = ["main"]`, two steps on a Mac host:

| Step | What |
|---|---|
| `build` | `ci/xcframework --release`, then `swift test` and `ci/golden --require-cast` on the result |
| `tag` | `ci/release`: makes the release commit, tags it and pushes the tag, nothing else |

Each step ends at once when the tag for the version exists, so a promotion that does not change the version
releases nothing and running the pipeline twice does what running it once did. The owner's go is the promotion
itself: the version line came through review, and only the owner moves main. If a second go is wanted,
`approve = true` on the `tag` step makes it a run card.

**Consumers pin the tag:**

```swift
.package(url: "<plush>", exact: "0.2.0")
```

```toml
plushspec = { git = "<plush>", tag = "v0.2.0", version = "0.2.0" }
```

**The bump job** is one entry in each consumer's fleet config, shaped like drover's built-in gatekeeper job. The
owner applies it as a config proposal.

```toml
[fleet.<consumer>.job.plush]
every = "1d"
check = "ci/plush-pin"
vars = "pinned {old}, latest {new}"
title = "plush: bump pin to {new}"
role = "impl"
body = "Move the plush pin from {old} to {new} in one PR; fix what breaks; land it green."
```

`ci/plush-pin` is about ten lines in the consumer: it reads the pin from the manifest and the newest `v*` tag
with `git ls-remote --tags`, prints `pinned <old>, latest <new>` and exits 1 when they differ. A current pin
files nothing; one open issue at most.

## 11. The golden gate

**A set** is a folder of plush, scene and prop files with a `golden/` folder beside them. There are two:
`spec/fixtures/` in plush, and the cast at the commit `ci/cast.pin` names. A shot's scene finds its props in
its own set, by id.

```
golden/shots.json                  what is drawn
golden/<major.minor>/<shot>.png    the reference pictures, as that plush version draws them
```

```json
{ "size": [360, 450],
  "shots": [
    { "name": "neutral-plush", "plush": "neutral-plush.plush.json", "scene": "neutral-scene.scene.json" },
    { "name": "neutral-plush+neutral-outfit", "plush": "neutral-plush.plush.json",
      "outfit": "neutral-outfit.outfit.json", "scene": "neutral-scene.scene.json",
      "poses": "neutral-poses.poses.json", "pose": "sit", "yaw": 0.6, "mood": "happy" } ] }
```

Every `*.plush.json` in a set is some shot's plush and every `*.prop.json` is placed by some shot's scene,
or the gate fails naming the file: neither a plush nor a prop can join the cast without a picture.

**The check** is `ci/golden`, the gate `.gatekeeper/gates/golden.toml` on a Mac host (`ci/xcframework &&
ci/golden`; it reads the crates, the Swift sources, `spec/`, the manifests, `ci/golden` and `ci/cast.pin`):

1. For each set it runs `plush-snapshot golden --set <dir> --version <Cargo.toml's major.minor> --out
   target/golden/<set>`, which draws every shot.
2. Each drawing is compared with the picture in the newest version folder not above its own version. A pixel
   differs when a channel is off by more than a tolerance; a shot fails when more pixels differ than a budget.
   Both numbers are constants of `ci/golden`, set in its slice from one sha drawn on each fleet host.
3. A failed shot prints `golden: <set>/<shot>: <n> px differ`; a missing folder or picture prints which. The
   drawing and a difference picture are kept beside the gate's log (`[[upload]]`). Exit 1.
4. The cast: `PLUSH_CAST` is a git address the fleet's check command sets. `ci/golden` fetches the one pinned
   commit into a scratch folder. Unset, it prints `golden: cast not drawn (PLUSH_CAST unset)` and checks the
   fixtures alone; `--require-cast` makes that an error.
5. A folder whose version has a tag must hold the pictures that tag holds: an edited or added one is exit 1.
   `ci/golden --write <set>` draws into the folder of the current version instead of comparing, and refuses
   a tagged one.

**A changed look**, as the third chart of §6:

1. The gate is red and names each shot. Not meant: the lane fixes the change.
2. Meant (the issue asks for it): the PR moves the minor version, writes the fixtures' new folder with
   `--write` if a fixture shot changed, and its lane ends its turn `blocked`, naming the kept pictures. That
   card is the owner's yes or no.
3. On yes, the orchestrator files the cast's issue: "pictures for plush `<version>`, drawn at `<the PR's
   head>`". Its lane runs that sha's `ci/golden --write` from a scratch checkout into the cast's
   `golden/<version>/`. The plush lane waits on that issue.
4. The plush PR sets `ci/cast.pin` to the cast's new commit. The gate compares as ever, so it is green only if
   the cast's new pictures are what this PR draws.
5. The PR merges; the promotion tags the version. The cast's bump PR pins the tag and drops the older folder.

**The first pictures** are drawn by plush-kit at bbe880e, a `plush-snapshot` call a shot, in a plush-kit
checkout: the neutral plush's for slice 19, the cast's by the cast's own issue before slice 20. Version 2
files are what plush-kit reads, and plush reads them through the converter, so both draw the same files.
The rooms are the exception: plush-kit draws its own, plush draws the cast's props, so the cast writes those
props against its pictures before slice 20 (§13). `neutral-yard` has no plush-kit picture: its first one is
plush's own drawing, in slice 19.

**The cast pin moves** by a job in plush's fleet shaped like §10's bump job: `ci/cast-pin` prints `pinned
<old>, latest <new>` from `ci/cast.pin` and the cast's staging head, so a new plush in the cast is drawn
within a day. **The cast's own gate** (its issue, after v0.2.0) draws with its pinned tag and compares with
the folder for it, so a recipe PR there brings its own new picture.

## 12. The walk and the ground

```rust
// plushspec::walk
pub struct GroundPoint { pub height: f32, pub slope: [f32; 2] }            // up, in the figure's units; the rise along x and along z
pub trait Ground { fn at(&self, x: f32, z: f32) -> GroundPoint; }          // all that plush knows of a world
pub struct Level(pub f32);                                                 // a flat floor at one height

pub enum Feet { Placed, AsPosed }                                          // AsPosed: a sit or a lie keeps its own legs
pub struct Walk<'a> { pub towards: Option<[f32; 2]>, pub pose: &'a PlushRigPose, pub feet: Feet }
pub struct Stance {
    pub place: Placement,                                                  // the figure on the ground, facing its way
    pub pose: PlushRigPose,                                                // the caller's pose with the walk's legs, arms, roll and tail
    pub ears: f32,                                                         // the gait's ear bounce, for the ear channels
    pub speed: f32,                                                        // 0 standing, 1 at the gait's pace
    pub arrived: bool,
}
pub struct Walker { /* where it stands, its heading and phase, each foot's point and whether it is planted */ }
impl Walker {
    pub fn new(plush: &Plush, at: [f32; 2], heading: f32) -> Self;
    pub fn step(&mut self, dt: f32, walk: &Walk, ground: &dyn Ground) -> Stance;
}
```

A slope is two rises, not a normal: no answer can point down or have no length, and a wall is not ground.
The bindings export the trait with `with_foreign`, so the Swift protocol is generated from it and a Swift
type answers the Rust walker (§5).

**What the walker does.** Slice 5 writes the formulas into MATH.md §5, beside the gait's.

1. It walks straight at the spot at `gait.pace`, easing in and out and turning as it goes, and has arrived
   within 3 cm. The way round anything is the caller's: it gives the next spot.
2. The phase moves with the distance walked: one cycle every four `stride_length`s. A foot that landed short, as
   the figure slowed or set out, is left sooner, so no foot trails its spot by more than about a stride.
3. A foot is planted while MATH §5 gives it no lift. A planted foot keeps its point on the ground: its height
   is the ground's there, and the sole tilts with the slope up to a limit. A sharp turn that takes the body more
   than about a stride away draws the foot along, and so does a stride too long for the leg's reach. A walk that
   faces its spot does not, at any stride or pace the leg reaches and through any stops.
4. A lifted foot travels from where it left to where it lands, a stride ahead on the ground asked there,
   `step_height` over the straight line between the two.
5. The hips ride at the pose's own height over the two feet's ground, with the gait's bob. Each leg's hip,
   knee and ankle angles are solved from the hip joint to the foot over the rig's two bones and written into
   the pose. A planted foot far from the hip brings the hips down, but
   not so far that the other leg, with no room to place its foot, puts it in the ground. A leg bends to lift its
   foot over a step that its way would cut through, and only where it cannot bend does the figure rise instead. A pose
   lower than the legs can fold is held up by them: no foot goes under the ground, on a level floor either.
6. Standing, both feet are planted under the hips. On a slope the figure stays upright and the soles tilt.
7. `Feet::AsPosed` stands the figure on the ground under it and leaves the pose's legs alone. From there it gets up with
   its hips where they lay. If they lay too low for its legs to fold under them, one foot stands ahead and one behind,
   and both stay where they are until it walks.
8. It asks the ground at most four times a step: at each foot's point and under each ankle off its spot, or, as posed,
   under the figure and at each foot. It keeps no answer for the next step, so a floor that moves works. It draws no
   random number.

**The tests**, through `Walker` alone, on a level floor, a ramp and a kerb:

- `walk-conformance-v2.json`: the stance every tenth step, to 1e-5;
- a planted foot's point does not move while it is planted, through stops and new spots straight ahead and at
  other strides and paces, and no sole is under the ground when it lands;
- on the level floor at full pace, the arms, the roll, the tail, the ears and the bob are `sample_gait`'s at
  the same phase, so the walk stays tied to MATH §5 and its vectors;
- it arrives; a counting ground is asked no more than four times a step;
- in Swift, through the bindings: a Swift ground that is a ramp gives the same stances as the Rust one.

**On plush's own stage** `PlushStageState.ground` is `level(height: 0)` until the app sets one. The stage
picks a walk spot from the scene's `waypoints` as plush-kit does, the walker walks there, and a prop is not
ground. An app with a world of its own steps a `Walker` itself and fills the rig from its stance.

## 13. Scenes and props

**A prop** (`*.prop.json`, `prop.schema.json`) is a body and its paint, and nothing else:

```json
{ "schema_version": 3, "id": "neutral-block", "display_name": "Neutral Block",
  "body": {
    "let": [["box", "length(max(abs(p - vec3(0.0, 0.12, 0.0)) - vec3(0.2, 0.1, 0.2), vec3(0.0, 0.0, 0.0))) - 0.02"]],
    "materials": ["wood"],
    "parts": [{ "material": "wood", "d": "box", "layer": 0 }],
    "bound": [[-0.22, 0.0, -0.22], [0.22, 0.24, 0.22]],
    "paint": { "wood": { "base": { "alb": "lin(vec3(0.5, 0.36, 0.24))", "spec": "0.0", "gloss": "8.0",
                                   "wrap": "0.0", "sheen": "0.0", "emit": "vec3(0.0, 0.0, 0.0)" } } } } }
```

- Its keys are those four. `rig`, `gait`, `voice`, `palette` or any other is refused by name, as an outfit's
  stray key is.
- The body is BODY.md's language on one space: `p` is the prop's own point, the placement already taken off.
  A space may sit on `root` alone. No joint point, no palette and no channel of a plush's life is in scope: an
  expression naming one does not type-check.
- One channel is the prop's own: `time_of_day` (0 day, 1 dusk, 2 night), so a lamp can glow at night.
- Looks in full, as in a plush (§7): every material's base sets its six fields; every part has its `layer`.
- `bound` lists the points a sphere is drawn round. Without it the prop has no edge (a floor, a wall) and is
  asked at every step.
- A part may name the material `sky`, which no file paints: where it wins, the renderer draws the backdrop.
  A window is such a part.

**A scene** (`*.scene.json`) moves to version 2:

```json
{ "schema_version": 2, "id": "neutral-yard", "display_name": "Neutral Yard",
  "backdrop": { "sky": { "day":   [[0.76, 0.90, 0.98], [0.36, 0.66, 0.94]],
                         "dusk":  [[0.98, 0.56, 0.36], [0.24, 0.22, 0.48]],
                         "night": [[0.08, 0.13, 0.26], [0.03, 0.05, 0.13]] } },
  "camera": { "target": [0.0, 0.85, 0.0], "distance": 3.4, "height": 1.15, "focal_length": 2.45 },
  "lighting": { "key_dir": [0.35, 0.82, 0.72], "accent_pos": [-1.38, 0.52, -0.76], "accent_color": [1.0, 0.68, 0.34],
                "accent_power": [0.0, 0.0, 0.0], "day_key": [1.22, 1.15, 1.05], "…": "the other five, as in version 1" },
  "waypoints": [{ "pos_xz": [0.0, 0.0], "yaw": 0.0 }, { "pos_xz": [0.45, 0.2], "yaw": -0.35 }],
  "props": [{ "prop": "studio", "at": [0.0, 0.0, 0.0], "yaw": 0.0, "scale": 1.0, "shadowed": true },
            { "prop": "neutral-block", "at": [0.9, 0.0, -0.4], "yaw": 0.5, "scale": 1.0, "shadowed": false },
            { "prop": "neutral-block", "at": [-0.8, 0.0, -0.6], "yaw": 0.0, "scale": 1.5, "shadowed": false }] }
```

- `backdrop` is what is drawn where no prop is: the sky, as a horizon and a zenith colour for day, dusk and
  night. Its clouds, moon and stars are the renderer's own, held by the pictures as the fur is.
- `props` places props by id, any of them more than once. `shadowed` says whether the figure's shadow falls
  on that placement. The file holds no path: the caller hands over the props it has read, and a scene naming
  one it was not given is refused, `PropMissing`, by id.
- `waypoints` are the walk spots; the key keeps its name. A spot's height is the ground's (§12).
- The renderer reads every number here. Nothing about a room, a light or a lens stays in a shader.

| In version 1 | In version 2 | The step (`scene_v1.rs`) writes |
|---|---|---|
| `backdrop`: `room`, `outdoor` or `studio`, each a room in plush-kit's shader | `backdrop.sky`, and `props` | plush-kit's sky colours; one placement of the prop whose id is the old name, at the origin, shadowed |
| `lighting`: nine fields, none of them read by plush-kit | the nine, read, and `accent_power` for day, dusk and night | the numbers plush-kit lit with: its key, its fill, and its lamp's place and power for that backdrop |
| `camera.focal_length`: not read | read | 2.45, plush-kit's number |
| `camera`'s other fields, `waypoints` | the same | unchanged |

The step writes what version 1 drew, over what its file said and nobody drew. Its keeper supplies the prop
the old name now points at: plush's fixtures hold `studio`, and the cast writes its own three.

```rust
// plushspec
pub struct Prop { /* the recipe and its resolved body */ }
impl Prop {
    pub fn read(json: &str) -> Result<Self, PlushSpecError>;
    pub fn id(&self) -> &str;
    pub fn materials(&self) -> &[String];
    pub fn bounds(&self) -> Option<[[f32; 3]; 2]>;                         // none: it has no edge
    pub fn sample(&self, p: [f32; 3], time_of_day: f32) -> Result<BodySample, BodyError>;
}
pub struct SceneSky { pub day: [[f32; 3]; 2], pub dusk: [[f32; 3]; 2], pub night: [[f32; 3]; 2] }
pub struct SceneBackdrop { pub sky: SceneSky }
pub struct ScenePlacement { pub prop: String, pub at: [f32; 3], pub yaw: f32, pub scale: f32, pub shadowed: bool }
pub struct SceneSpec { /* as today, and: */ pub backdrop: SceneBackdrop, pub props: Vec<ScenePlacement> }
pub fn convert::scene(json: &str) -> Result<Converted, PlushSpecError>;

// wgsl-writer
pub const PLACED_BYTES: usize;
pub fn props_shader(scene: &SceneSpec, props: &[&Prop]) -> Result<Shader, PropMissing>;
pub fn placed_bytes(scene: &SceneSpec, props: &[&Prop], time_of_day: f32) -> Result<Vec<u8>, PropMissing>;
```

**The tests**, through `Prop::read`, `SceneSpec::from_json_str`, `convert` and the writer:

- the block's samples at fixed points, to 1e-5, as new cases of the body fixture;
- a prop with a `rig`, a `d` naming `paw_L` or `palette.fur`, a material short of `emit`: each refused, named;
- `v1/neutral-scene.scene.json`, converted, equals the version 2 neutral scene; again, unchanged; version 3
  is refused by number;
- `neutral-yard` with `studio` and the block validates in naga; without the block it is `PropMissing`;
- on a Mac, the joined Metal library compiles, and a compute kernel gives the block's fixture distances
  through `plush_props_distance` at both placements.

**Who builds a world.** On plush's stage, the scene file does. In a game, the engine does: its adapter reads
no scene, answers `Ground` from the engine's world, and may give a prop's `sample` to the engine's baker as
it gives a plush's, if a game wants one.
