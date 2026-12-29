# AGENTS.md — plush

Guidance for coding agents working in this repository. `CLAUDE.md` imports this file; edit this one.

`plush` is a pure-Rust Cargo workspace for procedural SDF plush characters: the PlushSpec format, one
CPU core, a WGSL shader writer for `wgpu` hosts, Animalese speech, and two crates for the `loom` engine:
the adapter and the sewn toys. See `README.md` for goals and non-goals, and `docs/architecture/plush-workspace/` for the ADR.

## Workspace layout

| Path | Crate | What it is | May use |
| --- | --- | --- | --- |
| `crates/plushspec` | `plushspec` | Character, outfit, scene, prop and pose format and the CPU evaluator (read, resolve, rig, pose, gait, walk). The single source of truth. | — |
| `crates/plush-wgsl` | `plush_wgsl` | Pure-Rust WGSL shader generator: a plush's body, the shared helpers, the `PlushRig` bytes, for a host's own `wgpu` pass. Dev tests validate the output with `naga`. | `plushspec` |
| `crates/plush-animalese` | `plush_animalese` | Procedural, data-driven Animalese speech synthesis and visemes. | `plushspec` |
| `crates/plush-loom` | `plush_loom` | Engine adapter: hands Plush SDF fields, poses and materials to `loom`. | `plushspec`, `plush-wgsl` |
| `crates/plush-sewn` | `plush_sewn` | Toys sewn as one skin with fitted clothes, drawn by `loom`. Guide: `docs/sewn-toys.md`. | `plushspec`, `plush-loom` |

Other paths:

- `spec/MATH.md`, `spec/BODY.md` — the maths reference and the body language.
- `spec/schemas/` (also `schema/`) — JSON Schemas for `.plush.json`, `.outfit.json`, `.poses.json`, `.scene.json`, `.prop.json`, `.motion.json`, and single primitives.
- `spec/fixtures/` (also `fixtures/`) — neutral test plush, scenes and conformance fixtures; older versions under `v1/`, `v2/`.
- `crates/plushspec/src/convert/` — steps that convert older schema versions.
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
That list, `law_lists.rs`, names each file alone. Only a law or property that a gate runs counts: not one that is off, ignored or empty.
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
- **Neutral format only.** No private character recipes, brand names or app-specific assets; they live in each app's own repository.
- **Exact math.** Every formula in `spec/MATH.md` matches the fixtures (`spec/fixtures/sdf-conformance-v1.json`,
  `spec/fixtures/body-conformance-v2.json`) in `plushspec` to `<= 1e-5`, and emitted WGSL validates cleanly with `naga`.
- **Versioned schema changes.** A breaking change bumps `schema_version` and ships the step from the version
  before in `crates/plushspec/src/convert/` in the same PR. Readers convert older files and refuse only newer
  ones with `UnsupportedSchemaVersion`.
- **Runner labels.** Never hardcode runner labels in `.github/workflows/ci.yml` (it is frozen); use `GATEKEEPER_RUNNERS`.

## Architecture checks (`.drover/arch.toml`)

- Layers follow the "May use" column above; `plushspec` depends on no other workspace crate.
- Only `crates/plush-loom/Cargo.toml` and `crates/plush-sewn/Cargo.toml` name `loom` or `wgpu`. The other crates give shader text and bytes and open no GPU device.
- `naga` appears only in `crates/plush-wgsl/Cargo.toml`, as a dev-dependency.
- No speech-to-text or text-to-speech engines in `crates/` or `spec/`; the format carries a neutral `tts_voice` hint.
- No terrain in crate sources: plush asks the host's `Ground` one point at a time.
- Old schema keys and names live only in `crates/plushspec/src/convert/`.
- Size limits: Rust files `<= 300` lines, functions `<= 60` lines; `Cargo.toml` files `<= 100` lines; workflow files `<= 200` lines.

## Code style

- Workspace lints apply to every crate: `unsafe_code` is forbidden, clippy `pedantic` is on, and `unwrap`,
  `expect`, `panic`, `todo`, `unimplemented`, `dbg!`, indexing, `as` conversions, printing, and
  `#[allow(...)]` without `reason` are denied.
- Commit messages: `component: imperative summary`.
