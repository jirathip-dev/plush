# plush Rules

1. **Neutral format only.** Never commit private character recipes, brand names, or app-specific assets into `plush`; those belong in each private app repository.
2. **Exact math.** Every formula in `spec/MATH.md` must match the fixtures (`spec/fixtures/sdf-conformance-v1.json`, `spec/fixtures/body-conformance-v2.json`) in the Rust core (`plushspec`) to `<= 1e-5`, and the compiled shader must match the body fixture on Metal.
3. **Version breaking schema changes.** Bump `schema_version` on breaking changes so older readers return `UnsupportedSchemaVersion`.
4. **Zero-PR runner switching.** Never hardcode runner labels in `.github/workflows/ci.yml`; use `GATEKEEPER_RUNNERS`.
