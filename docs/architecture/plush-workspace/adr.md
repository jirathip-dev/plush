> **Amendment (2026-12-19 — Pure Rust + `wgpu`):** `plush-msl`, `plush-ffi`, and the Swift/Metal `PlushKit` (`Sources/`, `Tests/`, `Package.swift`, `ci/xcframework`) have been retired and removed (`a397b6812`). `plush` is now pure Rust + `wgpu` (`plushspec`, `plush-animalese`, `plush-loom`). On 2026-12-29 the WGSL writer crate, `wgsl-writer` below, was removed too (#138). On 2026-12-30 the recipe format went as well, with its body language, outfits, scenes, props, converter and baker (#139): a toy's body is described in one way now, a `plush-sewn` pattern (`docs/sewn-toys.md`).

# ADR: one plush workspace

## Summary

Decision: a new repo, plush, holds all of plush: five small Rust crates (core, shader writer, Metal step,
Animalese, Swift bindings) and one Swift package over a prebuilt framework; fresh history, no mesher. Files
move to schema 3 with every look written out, older ones converted; a gate holds each plush to its saved
picture. plush walks the figure and places its feet on ground that each app answers. A room is a scene file
and its props: plush ships a plain studio, the cast keeps the real ones. Slices: the owner makes the repo and
its fleet; then 22 pull requests (list: README). Open questions: none.

## The question

The plush maths is written twice (Swift and Rust), the body compiler twice (to Metal, and to WGSL in an
engine), across three repos pinned by raw shas. How is it built once, in one public-ready repo, and released?

## Given (the owner, 2026-12-05): recorded, not reopened

The issue's six decisions, then the four the owner added when answering the first version of this ADR (q5273),
the two rules added on answering the second (q5282) and the two added on answering the third (q5287).

| | Decision |
|---|---|
| Shape | Siblings. plush and the 3D engine know nothing of each other. A game that uses both holds a small adapter. The Swift apps use plush only. |
| Shape, 2026-12-14 | The shared adapter is the `plush-loom` crate here, by the owner's 2026-12-14 decision: the games share it, and only it depends on the engine. The core, the other crates and the Swift kit stay engine-free. |
| Shape, 2026-12-24 | Toys sewn as one skin are the `plush-sewn` crate, which may name the engine beside `plush-loom` and use `plushspec` and `plush-loom`, never the reverse, by the owner's 2026-12-24 decision. |
| Public-ready | One plush workspace: the format, one Rust core, the Swift and Metal kit, Animalese. plush-kit folds in. Fixtures use generic shapes only. |
| The cast | Its own small private repo, data only, pinned by the apps. It never comes into plush. |
| One implementation | Rust parses, resolves, evaluates the SDF and emits WGSL. naga turns WGSL into MSL. Swift calls the core over UniFFI, as an XCFramework. The Swift maths twin and the Swift to MSL compiler go. |
| Voice | Animalese stays in plush. WhisperKit and Kokoro leave for the one app that talks. The format's voice field becomes a neutral `tts_voice` hint the app maps. |
| Releases | Promote to main, tag semver releases from v0.2.0. Consumers pin the tag. A bump job opens their update PRs. |
| The repo (q5273) | The workspace is a new repo, plush, not plushspec. Its history is fresh: plain files copied at named shas, plush-kit's from its staging head (bbe880e or later). plushspec and plush-kit stay private and are archived. |
| The mesher (q5273) | Not plush's. The engine's generic baker (its issue #113) meshes any shape a caller gives it. There is no `plush-bake`. |
| The release host (q5273) | It gets the two iOS Rust targets. |
| Licences (q5273) | The licence list gains Zlib, MPL-2.0 and Apache-2.0 WITH LLVM-exception, for naga and UniFFI. |
| Golden renders (q5282) | plush CI draws every plush in the cast and compares each with a saved reference picture. A core PR that changes any plush's look fails CI naming it, until the change is fixed or the new pictures are approved and released as a new version. |
| The converter (q5282) | Each plush file carries its format version and writes its looks out in full, with no reliance on core defaults. A schema change ships a converter (version 2 to 3: a CLI step and a library call), so schema 3 converts version 2 files instead of refusing them. |
| The walk and the ground (q5287) | plush owns the gait and the foot placement. It defines a ground query, a Rust trait and a Swift protocol: the ground's height and slope at x, z. Each host app, and a game's adapter, answers it. plush never knows the terrain. |
| Scenes and props (q5287) | The format gains a generic scene file (camera, lighting, walk spots, backdrop) and a prop: a recipe with a body and a look but no rig, gait or voice, drawn by plush's renderer like any plush. The real rooms and props stay in the private cast. In a game the engine still builds the world. |

## Decided here

### 1. How the Rust side is split

| | Option | For | Against |
|---|---|---|---|
| A | one crate with features | one name to depend on | a feature slip pulls naga or uniffi into a game; no boundary a check can see |
| **B** | **a crate a step: `plushspec`, `wgsl-writer`, `plush-msl`, `plush-animalese`, `plush-ffi`** | a game builds only what it names; each boundary is an `arch.toml` layer | five manifests |

B. Only `plush-msl` links naga, only `plush-ffi` links uniffi. The core keeps the name of the format it reads,
`plushspec`: the repo is plush, the format is PlushSpec.

### 2. How a host's own shader calls the body

| | Option | For | Against |
|---|---|---|---|
| A | the generated text declares the rig as a bound uniform | shortest calls | one rig a module: the kit's fur pass reads a rest rig and a live rig; plush would pick the host's bindings |
| **B** | **the rig is a parameter of every generated function** | any rig, any binding; the Metal text has the same plain signatures | a 1 KB struct passed by value, which shader compilers inline; not yet timed |
| C | rewrite the kit's own Metal shaders in WGSL too | one shading language | about 60 KB of working shader rewritten for no second user |

B. The kit's fur, face and backdrop shaders stay hand-written Metal and call four generated functions. Slice
14 times a frame against plush-kit's published numbers. If by-value costs time, the Metal text alone is
written from form A: naga turns the bound uniform into a by-reference parameter, and no caller's line changes.

### 3. What crosses to Swift

| | Option | For | Against |
|---|---|---|---|
| A | UniFFI derives on the core's own types | no second list of fields | the public core depends on uniffi; a framework of several binding modules |
| **B** | **one bindings crate: opaque handles and flat records** | uniffi in one crate; one generated Swift file, one header | records repeat some fields; the compiler checks each conversion |
| C | a hand-written C header | no generator | unsafe on both sides, by hand |

B.

### 4. Where the XCFramework lives for SwiftPM

| | Option | For | Against |
|---|---|---|---|
| A | a zip at a URL, its checksum in `Package.swift` | small repo | the forge is local: nothing serves a URL; a private mirror needs a token on every host; the checksum needs a release commit anyway |
| B | a second, binary-only repo | clean source repo | a fourth repo; two tags a release |
| **C** | **in git, only in the tag's own commit** | works from the local forge and any mirror with git alone (run: README); Swift and Rust pin the same tag | each release adds the three static libraries to the repo's objects |
| D | each app builds the Rust in Xcode | no artefact | Rust and iOS targets on every app host; SwiftPM cannot run cargo |

C. Main and staging never carry the binary. Moving to A later changes one line of `Package.swift` in the
release commit and nothing in a consumer.

### 5. How schema 3 and its converter are built

The owner gave the converter and the looks in full (q5282). Left open: where the conversion runs.

| | Option | For | Against |
|---|---|---|---|
| A | the version 3 types also take the old key and keep their defaults | no new code path | two ways to say one thing, for good; a default changed in the core changes every old file's look |
| B | schema 3 only, version 2 refused: this ADR's first answer | one key | the owner said no: every file breaks at once |
| **C** | **one step a version, on the JSON tree, run by the reader before it decodes** | the types know only version 3; an old default is frozen in the step that writes it out, never in the core; a later schema adds one step | an old file is parsed twice |

C. The same step is the library call and the CLI. Plush and outfit files both move to 3: the cast's outfit
leans on the same defaults (a material's paint, shapes §7). Plush version 1 has no step: no file of it is
left. Scenes get a step of their own, from 1 to 2 (choice 10).

### 6. Where Animalese lives

| | Option | For | Against |
|---|---|---|---|
| A | the whole engine stays Swift | no work | a Rust game writes the note table and the synth again |
| **B** | **notes, synth and mouth shapes in Rust; Swift keeps only the audio output** | one implementation; a game feeds the same synth to its own audio | the audio callback crosses the binding once a buffer |

B.

### 7. How the new repo is filled

The owner gave the repo, the fresh history and the named shas. Left open: what is copied, and when.

| | Option | For | Against |
|---|---|---|---|
| A | both trees in one import commit, then delete and rename in later PRs | one copy step | the Swift twin, the second compiler, the speech pipeline and the old shader names sit in a public history for good |
| **B** | **plushspec's kept files in one import PR; each plush-kit module copied by the slice that brings it in, already renamed and rewired** | nothing that goes away is ever committed; each PR is small and names its source sha | plush-kit's files arrive over five PRs |

B. The import leaves the Swift twin behind, so plush has no Swift package until slice 12. This issue's own PR
is these docs alone; plushspec's staging head after it merges is the import sha, so the ADR travels with the
files. plush-kit's shader names built on the first character's name are renamed on the way in. The owner's
private-names list is checked by the hygiene gate on every PR from the first, as the engine's fleet does it:
plushspec's own fleet, being private, skips that check today.

### 8. Where the reference pictures live, and how a new look is approved

The owner gave the rule (q5282). Left open: the cast is private and never comes into plush, yet plush's CI
draws it.

| | Option | For | Against |
|---|---|---|---|
| A | every picture in plush | one repo, one PR | the cast's faces and names in a public repo |
| **B** | **the fixtures' pictures in plush; the cast's in the cast, in a folder named for the plush version that drew them; plush holds the sha of the cast commit it draws** | the cast stays private; a public clone still has a working gate; one plush sha always meets the same pictures | a new look is a PR in each repo |
| C | none saved: draw the last release beside the PR | nothing to keep | no picture the owner saw and approved; every check builds two versions |

B. The gate reads the cast as data when it runs, from an address the fleet's check command gives it. plush
holds only `ci/cast.pin`, one sha: no name, no address, no dependency. Pictures of a tagged version are never
edited, so a changed look goes green only as a new minor version with a new folder of pictures, after the
owner's yes on the PR's card (shapes §11). The first pictures are drawn by plush-kit at bbe880e, so the move
to the Rust core has to draw every plush as it is drawn today.

### 9. Where the walk lives, and how it asks the ground

The owner gave the owner of the walk and the question it asks (q5287). Left open: the shape of both. Today
the walk is written in Swift inside plush-kit's renderer, with its own numbers, on a floor at one height; it
never reads the recipe's `gait`, which only the fixtures use (run: README).

| | Option | For | Against |
|---|---|---|---|
| A | plush gives the gait's numbers; each host places the feet | no new code | a walk an app and one more a game: what the owner ruled out |
| B | the host sends the heights with each step | nothing calls back across the binding | the host must first learn where plush wants its feet: two calls a step, and the foot rule leaks |
| **C** | **a walker in the core that is handed a ground to ask; the Swift protocol is generated from the Rust trait** | one walk; a host answers one question and learns nothing else; a flat floor is one line | the question crosses the binding up to three times a step, so the answer must be quick |
| D | the host hands over a height map | no call back | plush would hold the terrain: the owner said no |

C. The walker returns an ordinary pose and a placement, so the skeleton, the rig bytes and the shader do not
change (shapes §12). It walks straight to the spot it is given: finding a way round things is the host's.
The recipe's `gait` is read at last, and gains `pace`, the one number of the walk a version 2 file left to
plush-kit. plush-kit's hand-written walk is not copied.

### 10. What a scene and a prop are

The owner gave both (q5287). Left open: their shape, and what becomes of version 1's `backdrop`. Today that
key is one of three names, and each name is a room written by hand in plush-kit's Metal shader: a room, a
camp and a studio. The renderer reads no light from a scene file: the key light, the fill, the lamp and the
focal length are numbers in the shader (run: README).

| | Option | For | Against |
|---|---|---|---|
| A | keep the three names and their hand-written rooms; props are extras | no room is rebuilt | two real rooms in a public source; a new room is a plush release; the file's lights stay unread |
| **B** | **scene 2: the backdrop is the sky; everything solid is a placed prop, a recipe in the body language on one space, written by the same shader writer; the renderer reads every number from the file** | no room in plush's source; a new room is a cast PR; one language, one writer, one renderer | the cast rebuilds its rooms as props, held to its pictures; a room costs what its props cost |
| C | a prop is a mesh file | common tools | a second pipeline and a second look: not drawn like a plush |

B. A floor is a prop too, one without an edge. plush's fixtures hold a plain studio sweep and a block. The
version 1 step writes down what version 1 drew: plush-kit's lights, and one placement of a prop named as the
old backdrop, which the file's keeper supplies. A scene naming a prop it was not given is refused by that
name. plush-kit's three rooms are never copied (choice 7). A prop is not ground: on plush's own stage the
floor is level unless the app answers otherwise. A game reads no scene: its engine builds the world, and its
adapter answers the ground.

## Consequences

- A new primitive is written once: one function in the core, one WGSL helper, its fixture vectors, its BODY.md
  row. A core function with no WGSL fails a test.
- Swift no longer mirrors a GPU struct or a formula. A wrong binding fails the Swift fixture test; a wrong
  shader fails the Metal fixture test.
- The Swift package needs the framework before it builds: `ci/xcframework` runs before `swift test`, locally
  and in the gate. Building the framework for all three platforms needs the two iOS Rust targets on the release host:
  the owner's run card, before slice 21.
- plush has no Swift package until slice 12. Nothing breaks: every consumer still pins a sha of the old repos,
  which stay where they are until the consumer moves.
- plush makes no mesh for a game. The game's adapter is a closure from a point to plush's sample, given to
  the engine's baker with the box `Plush::bounds` returns. The Swift stage keeps its own Metal bake.
- The old repos' issue numbers mean nothing in plush. Each slice's issue there quotes what it needs from this
  ADR, which sits in plush's own `docs/architecture/plush-workspace/`.
- No file is refused for being old. The reader converts a version 2 file each time it reads one; the cast
  rewrites its files once with `plush-convert`, in the PR that pins v0.2.0. A file newer than the reader is
  still refused.
- A core default can no longer change a look: a version 3 file leaves none to the core, and what the renderer
  itself decides (fur shells, lighting) is held by the pictures. A meant change costs a PR in each repo, the
  owner's yes and a minor version.
- The golden gate needs the cast reachable: the fleet's check command sets `PLUSH_CAST`. Without it, as in a
  public clone, the gate draws the fixtures only and says so; the release pipeline refuses to run without it.
  Its log names the cast's plushes and stays on the fleet's hosts; PR text never repeats them (the hygiene gate).
- If the new shader path cannot draw within the tolerance of plush-kit's pictures, slice 19 shows it, as the
  first changed-look card.
- The walk changes: it follows the recipe's `gait` and plants its feet, where plush-kit swung the legs by its
  own numbers. No picture holds it, as every shot is a still; its fixture and its rules do (shapes §12).
- The ground is asked on the thread that steps the walker, up to three times a step. An answer that waits
  stalls the frame.
- A scene's lights and focal length are read for the first time. The version 1 step writes plush-kit's
  numbers over the file's own, which were never drawn, so a converted scene draws as before; its keeper
  changes them afterwards as a changed look.
- The cast rebuilds its three backdrops as props before plush's gate draws it (slice 20), held to the
  pictures plush-kit drew. A room that cannot be matched within the tolerance is a changed-look card there.
- An app with a world of its own keeps drawing it. It takes from plush the walker and answers the ground.
- v0.2.0 is one cut-over for consumers: schema 3 (version 2 still reads), new Swift module names (`PlushSpec`
  becomes `PlushCore`, `PlushVoice` becomes `PlushAnimalese`), the speech pipeline in the app.
- New dependencies, both named by the owner. Resolved today: naga 31.0.1 adds 33 packages to `Cargo.lock`,
  uniffi 0.33.0 adds 80. Each is past the deps gate's limit of 2, so its commit carries a `Deps:` line naming
  its slice's issue, which quotes the owner's decision.
- `deny.toml` changes with them, as the owner allowed. Its licence list gains `Zlib` (one of naga's packages), and
  `MPL-2.0` (uniffi's own nine crates) and `Apache-2.0 WITH LLVM-exception` (one of uniffi's packages). Both
  trees hold two versions of `syn`, which `multiple-versions = "deny"` refuses: that one name is skipped.
  MPL-2.0 asks that changes to uniffi's own files be published; plush changes none.
- The repo's objects grow by the three static libraries a release. Measured for naga's share: 6.0 MB a slice
  stripped, 1.5 MB compressed, so a release adds some megabytes, not tens. The first release PR reports the
  real number; past a size the owner dislikes, option 4A is one line away.
- plushspec takes no PR after the import sha. plushspec and plush-kit are archived, still private, once the
  app pins v0.2.0. The engine's own plush branch is replaced by its issue #113.

## Hot files

plush is new, so nothing is hot yet. The slices all touch `Cargo.toml`, `Cargo.lock`, `Package.swift` and
`.drover/arch.toml`, so they are queued as one serial group and never meet.

One list would turn hot afterwards: the body language's function table (`body/builtins.rs`, one row a function:
its name, its types, its CPU code and its WGSL), which every new primitive edits. Slice 22 turns it into a
folder, one file a function (its name, its types, its CPU code) in `crates/plushspec/src/body/functions/`, with its WGSL beside the writer
in `crates/wgsl-writer/src/functions/`. Both are collected by the crate's build script; the old list is frozen.

The two new lists are folders from the start: a converter step is one file a kind and version in
`crates/plushspec/src/convert/`, and the golden gate is one more file in `.gatekeeper/gates/`, already collected.

## The `arch.toml` lines

Slice 1 writes plush's `.drover/arch.toml`: plushspec's file with its three Swift bans replaced by these. A
layer or ban whose paths do not exist yet matches nothing until its slice lands. The engine ban covers the manifests and the spec, not all source: a dependency cannot be
used without its manifest line, and a plain-text ban on source would also catch words such as "bloom". The
cast is kept out the same way, without naming it: the Swift package may declare no package dependency at all,
and cargo-deny already refuses an unknown git source.

```toml
[[layer]]
name = "core"
paths = ["crates/plushspec/src/**"]
mods = ["plushspec"]
may_use = []

[[layer]]
name = "wgsl"
paths = ["crates/wgsl-writer/src/**"]
mods = ["wgsl_writer"]
may_use = ["core"]

[[layer]]
name = "msl"
paths = ["crates/plush-msl/src/**"]
mods = ["plush_msl"]
may_use = []

[[layer]]
name = "animalese"
paths = ["crates/plush-animalese/src/**"]
mods = ["plush_animalese"]
may_use = ["core"]

[[layer]]
name = "ffi"
paths = ["crates/plush-ffi/src/**"]
mods = ["plush_ffi"]
may_use = ["core", "wgsl", "msl", "animalese"]

[[ban]]
pattern = "loom"
paths = ["Cargo.toml", "crates/*/Cargo.toml", "Package.swift", "spec/**"]
reason = "siblings: plush never depends on the engine or names it in the format; a game holds the adapter"
comments = true
ignore_case = true

[[ban]]
pattern = "wgpu"
paths = ["Cargo.toml", "crates/**", "spec/**"]
reason = "plush gives shader text and bytes; it opens no GPU device from Rust"
comments = true

[[ban]]
pattern = "naga"
paths = ["crates/*/src/**", "crates/*/Cargo.toml"]
except = ["crates/plush-msl/**", "crates/wgsl-writer/Cargo.toml"]
reason = "only the Metal step links naga; the WGSL writer's tests validate with it"

[[ban]]
pattern = "uniffi"
paths = ["crates/*/src/**", "crates/*/Cargo.toml"]
except = ["crates/plush-ffi/**"]
reason = "the bindings are one crate; the core stays plain Rust"

[[ban]]
pattern = ".package("
paths = ["Package.swift"]
reason = "the Swift package depends on no other package: no cast, no speech library, no engine"
comments = true

[[ban]]
pattern = "WhisperKit"
paths = ["crates/**", "Sources/**", "Tests/**", "spec/**", "Package.swift"]
reason = "speech to text belongs to the app that talks"
comments = true

[[ban]]
pattern = "Kokoro"
paths = ["crates/**", "Sources/**", "Tests/**", "spec/**", "Package.swift"]
reason = "text to speech belongs to the app that talks; the format carries a neutral tts_voice hint"
comments = true
ignore_case = true

[[ban]]
pattern = "import Speech"
paths = ["Sources/**", "Tests/**"]
reason = "speech to text belongs to the app that talks"

[[ban]]
pattern = "terrain"
paths = ["crates/*/src/**", "Sources/**"]
reason = "plush asks the ground one point at a time through Ground; the terrain is the host's"
ignore_case = true

[[ban]]
pattern = "import Metal"
paths = ["Sources/PlushCore/**", "Sources/PlushRig/**", "Sources/PlushAnimalese/**"]
reason = "only PlushMetal draws"

[[ban]]
pattern = "import AV"
paths = ["Sources/PlushCore/**", "Sources/PlushRig/**", "Sources/PlushMetal/**"]
reason = "only PlushAnimalese plays audio"
```

The import still holds two old keys, so the ban on each comes with the slice that moves it into its step:
slice 2 adds the first, slice 6 the second.

```toml
[[ban]]
pattern = "default_tts_voice"
paths = ["crates/**", "Sources/**"]
except = ["crates/plushspec/src/convert/**"]
reason = "an old key lives only in the step that converts it; the types know the current version alone"

[[ban]]
pattern = "outdoor"
paths = ["crates/**", "Sources/**"]
except = ["crates/plushspec/src/convert/**"]
reason = "a version 1 backdrop name lives only in the step that converts it; plush's source holds no room"
ignore_case = true
```

Slice 22 adds, in the PR that converts the function table:

```toml
frozen = [".github/workflows/ci.yml", "crates/plushspec/src/body/builtins.rs"]

[[collect]]
dir = "crates/plushspec/src/body/functions"
glob = "*.rs"

[[collect]]
dir = "crates/wgsl-writer/src/functions"
glob = "*.wgsl"
```
