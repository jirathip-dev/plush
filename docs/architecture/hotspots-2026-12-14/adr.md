# ADR: hotspots, plush week of 2026-12-14 (#46)

## Summary

Decision: `.gatekeeper/config.toml` becomes a generated file. Its exported list turns into a folder, one small
file per public source file, and `.gatekeeper/assemble` builds `config.toml` from the folder and a base file.
Two PRs that each make a file public now add two different files and never touch the same line.
Slices: one, this issue's PR (it converts the file). Open questions: none.

## Where it stands

At `ba1f772` (staging, 12-19). The report: 7 of 11 merged PRs in 14 days touched the file, 2 conflicts
predicted, 0 update rounds.

| File | What it is today | Decision | Slice |
|---|---|---|---|
| `.gatekeeper/config.toml` | 52 lines. 33 are the `[rust.exported]` table, one line per public source file. 8 of the 11 commits that ever touched the file only added or removed rows there; the others created it, bumped the gatekeeper pin and added `[scope]` | `generated`: built by `.gatekeeper/assemble` from `.gatekeeper/config/`; the rows become `[[collect]]` files | 1 |

What makes it hot: every PR that adds a public module adds a row at the end of one table. The rows are
independent, but two PRs appending to the same spot conflict. The other sections (`[pin]`, `[scope]`,
`[cache]`, `[docs]`) change a few times a year and stay together in one base file.

## After

```
.gatekeeper/
  assemble                        builds config.toml; --check fails when it is stale
  config.toml                     generated: edit a part, never this file
  config/
    base.toml                     packs, integration, [cache], [scope], [docs], [pin]
    exported/
      plushspec.walk.ground.toml  "crates/plushspec/src/walk/ground.rs" = "public ground query: ..."
      plush-wgsl.shader.toml      ...
```

A part's name is its path without `crates/` and `src/`, `/` as `.`, no `.rs`. `assemble` refuses a part
that is not one `"<path>" = "<why>"` line, whose name does not match its path, or whose source file is gone.
The last rule means a PR that deletes a public file must delete its part too (a397b68 had to remove 8 rows
by hand). The parts are sorted by name, so the output does not depend on the order PRs merge.

A PR that makes a module public:

```console
$ echo '"crates/plushspec/src/walk/step.rs" = "public step a host reads off the walker"' \
    > .gatekeeper/config/exported/plushspec.walk.step.toml
$ .gatekeeper/assemble
$ git status --short
?? .gatekeeper/config/exported/plushspec.walk.step.toml
 M .gatekeeper/config.toml
```

When two such PRs meet, `config.toml` is the only shared file. It is `generated`, so the second PR reruns
`.gatekeeper/assemble` and never resolves a conflict by hand.

`.gatekeeper/run` keeps reading `[pin]` from `config.toml`, and gatekeeper keeps reading `config.toml`; neither
learns about the parts. The `[docs] watch` entry for `config.toml` still fires, since every part change
changes the generated file.

## Not chosen

- One part per crate (`exported/plushspec.toml`): the busiest crate would stay a list that PRs append to.
- Teaching gatekeeper to read a folder: a change in another repo, and the pin would have to move first.

## arch.toml lines (added by this PR)

```toml
generated = [".gatekeeper/config.toml"]
generate = ".gatekeeper/assemble"

[[collect]]
dir = ".gatekeeper/config/exported"
glob = "*.toml"
```
