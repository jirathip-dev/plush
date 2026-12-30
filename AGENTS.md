# AGENTS.md — plush

Guidance for coding agents working in this repository. `CLAUDE.md` imports this file; edit this one.

`plush` is a pure-Rust Cargo workspace for plush characters: the core that poses and walks a figure, Animalese speech, and
two crates for the `loom` engine: the adapter and the sewn toys. A toy's body is described in one way, a
`plush-sewn` pattern. See `README.md` for goals and non-goals, and `docs/architecture/plush-workspace/` for the ADR.

## Workspace layout

| Path | Crate | What it is | May use |
| --- | --- | --- | --- |
| `crates/plushspec` | `plushspec` | The rig, poses, pose library, gait, walk and saved soft motion. The single source of truth for them. | — |
| `crates/plush-animalese` | `plush_animalese` | Procedural, data-driven Animalese speech synthesis and visemes. | `plushspec` |
| `crates/plush-loom` | `plush_loom` | Engine adapter: body shapes, activities, gestures, faces and gear in `loom`'s types. | `plushspec` |
| `crates/plush-sewn` | `plush_sewn` | Toys sewn as one skin from a pattern, with fitted clothes, drawn by `loom`: the one way to make a toy. Guide: `docs/sewn-toys.md`. | `plushspec`, `plush-loom` |
| `xtask` | `xtask` | Not published, and no part of a toy: the TOML, YAML and Rust readers and the lists of laws and mutant gates that `plushspec`'s tests check this repo with. | — |

Other paths:

- `spec/MATH.md`, `spec/BODY.md` — the units, gait and walk; the rig, poses and soft motion.
- `spec/schemas/` (also `schema/`) — JSON Schemas for `.poses.json` and `.motion.json`.
- `spec/fixtures/` (also `fixtures/`) — the neutral figure, poses and motion, and the conformance fixtures.
- `.gatekeeper/` — the gate runner and its laws; `.drover/` — repo rules and the architecture check (`arch.toml`).

## Verification

Run all of these before pushing:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./.gatekeeper/run check --all --gate core/arch   # the drover arch check: layers, bans, sizes in .drover/arch.toml
```

For a targeted run, use `cargo nextest run -p <crate> <filter>`. `./.gatekeeper/run check` runs every gate the
changed files touch, as CI does.

Property tests (`proptest`) live in `property_*` modules, as `rust/proptest` runs only tests with `prop` in their path:
256 cases a PR, 10000 a night. `every_property_test_is_in_a_module_the_gate_runs` fails for one that lives elsewhere.
Commit the `.proptest-regressions` file a failure leaves beside its test, with the fix.
`plush-sewn` keeps its own beside the code: `form/solid/tests/property_solid.rs` holds `form/solid.rs` and all under `form/solid/`.
Take their `config()` from `count/tests/any.rs`: it leaves the number of cases to the gate, so the nightly run tries 10000.
`every_source_is_held_by_a_law_or_a_property_or_owed_by_name` holds the list of what neither holds yet: it only gets shorter.
That list, `xtask/src/law_lists.rs`, names each file alone. Only a law or property that a gate runs counts: not one that is off, ignored or empty.
A property holds the file it is beside and all in that file's own folder, but one beside a `mod.rs` or `lib.rs` holds that file alone.
The test cannot tell a weak property from a strong one: plant a fault in the source and see its property fail.
`proptest` is not built for wasm, so put `#[cfg(not(target_family = "wasm"))]` on the `mod` of each `property_*` and `any` there,
and of each `property_*` and `cycles` in `plush-loom`'s tests.
Keep `prop` out of the names of `plush-sewn`'s other tests, which bake whole toys: that gate would run each of them again.
`bug_133_no_sewn_test_runs_in_both_test_gates` fails for one that has it.

`rust/test` has a 600 s budget under `[budgets]` in `.gatekeeper/config/base.toml`, as a slow hosted runner takes over
1.5 times the usual 200 s. 600 s is the most `core/pr-speed` allows: past it, make the tests cheaper.

Line coverage (`.gatekeeper/gates/coverage.toml`) is a nightly gate that a plain `check` skips. To measure it on your host,
run `./.gatekeeper/run check --ci --nightly --gate local/coverage`.

Speed (`.gatekeeper/gates/bench.toml`) is a nightly gate for a quiet host, so a lane skips it. `.gatekeeper/bench [--base <rev>]`
runs `crates/plush-loom/tests/bench/speed.rs` at the base (`origin/main` by default, and in staging's nightly run) and at your
checkout, and fails if any benchmark is over 10% slower. For this checkout's times alone, run `cargo bench -p plush-loom --bench speed`.

Mutants are judged weekly. `rust/mutants` runs `cargo mutants` on the paths under `[rust.mutants]`, one build a mutant.
`.gatekeeper/gates/mutants-sewn.toml` runs `ci/mutants` on parts of `plush-sewn`: it builds all the mutants of a part once,
judges them with the unit tests and tries only what is left alive on the tests that bake whole toys. Before a push that
touches such a part, run `ci/mutants --unit plush-sewn/<part>`; `form` takes about three minutes. So test maths in the crate
itself, on small inputs. `exclude_re` in `.cargo/mutants.toml` is only for a mutant that no test can tell from the code.
`ci/mutants-test` tests `ci/mutants` on tiny crates in one to three minutes; `local/mutants-runner` runs it when either changes.
`every_source_is_judged_by_a_mutant_gate_or_owed_by_name` holds the list of what no gate judges yet: it only gets shorter.

Web (`.gatekeeper/gates/web.toml`) bakes the sewn test toys as wasm under `node` and compares their mesh counts with this host's.
Run it alone with `.gatekeeper/web`. `rust-toolchain.toml` names the wasm target, so rustup fetches it.

The libraries hold no doctests and set `doctest = false`, so no empty doc-test run is paid for. To add one, remove that
line from the crate's `Cargo.toml`; `a_library_that_skips_doctests_holds_none` fails until you do.

## Hard rules

- **Rust only.** No handwritten Swift/Metal `PlushKit`, no `plush-msl`, no `xcframework` builds in this repo.
- **One body format.** A toy's body is a `plush-sewn` pattern. The old recipe files (`.plush.json`) are gone (#139): add no
  second way.
- **Neutral format only.** No private characters, brand names or app-specific assets; they live in each app's own repository.
- **Exact math.** Every formula in `spec/MATH.md` matches the fixtures (`spec/fixtures/gait-conformance-v1.json`,
  `spec/fixtures/walk-conformance-v2.json`) in `plushspec` to `<= 1e-5`.
- **Versioned schema changes.** A breaking change bumps `schema_version` and ships the step from the version
  before in the same PR. A reader refuses every version it cannot read with `UnsupportedSchemaVersion`. `.motion.json`,
  the one versioned file, is at its first version.
- **Runner labels.** Never hardcode runner labels in `.github/workflows/ci.yml` (it is frozen); use `GATEKEEPER_RUNNERS`.

## Architecture checks (`.drover/arch.toml`)

- Layers follow the "May use" column above; `plushspec` depends on no other workspace crate, and only its tests
  use `xtask`.
- Only `crates/plush-loom/Cargo.toml` and `crates/plush-sewn/Cargo.toml` name `loom` or `wgpu`. The other crates open no GPU device.
- No speech-to-text or text-to-speech engines in `crates/` or `spec/`.
- No terrain in crate sources: plush asks the host's `Ground` one point at a time.
- Nothing in `crates/` or `spec/` names a `.plush.json` file.
- Size limits: Rust files `<= 300` lines, functions `<= 60` lines; `Cargo.toml` files `<= 100` lines; workflow files `<= 200` lines.

## Code style

- Workspace lints apply to every crate: `unsafe_code` is forbidden, clippy `pedantic` is on, and `unwrap`,
  `expect`, `panic`, `todo`, `unimplemented`, `dbg!`, indexing, `as` conversions, printing, and
  `#[allow(...)]` without `reason` are denied.
- Commit messages: `component: imperative summary`.
