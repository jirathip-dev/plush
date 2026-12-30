# plush Rules

1. **Neutral format only.** Never commit private character recipes, brand names, or app-specific assets into `plush`; those belong in each private app repository.
2. **Exact math.** Every formula in `spec/MATH.md` must match the fixtures (`spec/fixtures/gait-conformance-v1.json`, `spec/fixtures/walk-conformance-v2.json`) in the Rust core (`plushspec`) to `<= 1e-5`.
3. **Version breaking schema changes.** A breaking schema change bumps `schema_version` and ships the step from the version before in the same PR; a reader refuses every version it cannot read with `UnsupportedSchemaVersion`. The one versioned file, `.motion.json`, is at its first version, so there is no step yet (enforcer: the `a_reader_refuses_every_version_but_its_own_by_number` test).
4. **Zero-PR runner switching.** Never hardcode runner labels in `.github/workflows/ci.yml`; use `GATEKEEPER_RUNNERS`.
5. **Test the family.** Before the first PR, and after each review finding, test the realistic members of a fault's whole family and not only the reported case. For contact: fast, turning, starting from rest, stopping short, thin, wide, tapered, one link and many. For pictures: thin fibres, equal brightness, sky behind, one sample, the exact limit.
6. **Test each promise.** Before the first PR, turn every sentence of the issue that promises something into a test.
7. **Commit each step.** Commit after every finished step, also when it isn't perfect yet: only commits survive if the machine ends early.
8. **Block for normal use.** A review finding, other than those of rule 11, fails a PR only if it can happen in normal use of Plush: sizes, speeds, times and settings that a real scene or toy has. Name that realistic case in the finding. Extreme values, such as numbers near the limit of f32 or distances of a thousand kilometres, and theoretical cases are follow-ups.
9. **Name everything at once.** The first review tries to name every finding at once. From the second review on, check the earlier findings, the lines changed since, and what those lines can break. A new finding in unchanged code fails the PR only if it is one of those of rule 11.
10. **Ask the owner.** When a finding needs a decision from the owner, such as scope, a limit or a design choice, the review says "needs the owner's decision" and names the question. The builder then asks through Drover and does not repair again.
11. **Always fail these.** Private data, a security hole, lost or wrong saved data, a crash or a non-finite result in normal use, and a missing main goal of the issue always fail a PR.
