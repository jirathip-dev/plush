# plush Rules

1. **Neutral format only.** Never commit private character recipes, brand names, or app-specific assets into `plush`; those belong in each private app repository.
2. **Exact math.** Every formula in `spec/MATH.md` must match the fixtures (`spec/fixtures/sdf-conformance-v1.json`, `spec/fixtures/body-conformance-v2.json`) in the Rust core (`plushspec`) to `<= 1e-5`, and the emitted WGSL shader must validate cleanly via naga/wgpu.
3. **Version breaking schema changes.** A breaking schema change bumps `schema_version` and ships the step from the version before in `crates/plushspec/src/convert/` in the same PR; a reader converts older files and refuses only newer ones with `UnsupportedSchemaVersion` (enforcer: the step table's length in `convert/mod.rs` and the `every_converted_version_has_its_fixtures_and_step` test).
4. **Zero-PR runner switching.** Never hardcode runner labels in `.github/workflows/ci.yml`; use `GATEKEEPER_RUNNERS`.
