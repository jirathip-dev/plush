use crate::Checked;
use crate::ledger::Repo;
use std::path::PathBuf;

fn change(repo: &mut Repo, path: &str, from: &str, to: &str) {
    let text = repo.files.get(path).map(|text| text.replace(from, to));
    assert_ne!(text.as_ref(), repo.files.get(path), "{path}: no `{from}`");
    repo.files.extend(text.map(|text| (path.to_owned(), text)));
}

const PROPERTIES: [(&str, &[&str]); 15] = [
    ("plush-loom/src/arms", &[]),
    ("plush-sewn/src/count", &[]),
    ("plush-sewn/src/form/field", &["/areas", "/kept"]),
    ("plush-sewn/src/form/joints", &[]),
    ("plush-sewn/src/form/meets", &[]),
    ("plush-sewn/src/form/moved", &[]),
    (
        "plush-sewn/src/form/solid",
        &["/bounds", "/knobs", "/stout"],
    ),
    ("plush-sewn/src/form/tape", &[]),
    ("plush-sewn/src/form/weigh", &[]),
    ("plush-sewn/src/toy/cut", &[]),
    ("plush-sewn/src/toy/fit", &[]),
    ("plush-sewn/src/toy/gait", &[]),
    ("plush-sewn/src/toy/going", &[]),
    ("plush-sewn/src/toy/run", &[]),
    ("plush-sewn/src/toy/walk", &[]),
];

fn held_by(own: &str, more: &[&str]) -> (String, String, Vec<String>) {
    let source = format!("crates/{own}");
    let name = own.rsplit('/').next().unwrap_or_default();
    let mut held = vec![format!("{source}.rs")];
    held.extend(more.iter().map(|more| format!("{source}{more}.rs")));
    let module = format!("property_{name}");
    (source, module, held)
}

#[test]
fn a_property_that_is_taken_away_is_seen() -> Checked {
    let mut repo = Repo::here()?;
    let whole = repo.files.clone();
    for (own, more) in PROPERTIES {
        let (source, module, held) = held_by(own, more);
        let path = format!("{source}/tests/{module}.rs");
        let tests = format!("{source}/tests.rs");
        let inline = !whole.contains_key(&tests);
        let parent = if inline {
            format!("{source}.rs")
        } else {
            tests
        };
        let item = format!("mod {module};");

        repo.files.remove(&path);
        assert_eq!(repo.lost()?, held, "{path} is gone");
        for empty in ["", "proptest! {}", "#[test]\nfn a() {\n}"] {
            repo.files.insert(path.clone(), empty.to_owned());
            assert_eq!(repo.lost()?, held, "{path}: {empty}");
        }
        for (from, to) in [
            ("#[test]", "#[test]\n#[ignore]"),
            ("#[test]", "// #[test]"),
            ("proptest! {", "#[cfg(any())]\nproptest! {"),
        ] {
            repo.files.clone_from(&whole);
            change(&mut repo, &path, from, to);
            assert_eq!(repo.lost()?, held, "{path}: {to}");
        }
        for to in [
            String::new(),
            format!("// {item}"),
            format!("#[cfg(any())]\n{item}"),
        ] {
            repo.files.clone_from(&whole);
            change(&mut repo, &parent, &item, &to);
            assert_eq!(repo.lost()?, held, "{parent}: {to}");
        }
        repo.files.clone_from(&whole);
        assert_eq!(repo.lost()?, [""; 0]);
    }
    Ok(())
}

#[test]
fn a_property_gate_that_is_off_holds_nothing() -> Checked {
    let mut repo = Repo::here()?;
    let config = repo.config.clone();
    let all = PROPERTIES.map(|(own, more)| held_by(own, more).2);
    let mut all = all.concat();
    all.sort();
    let modules = repo.properties().count();
    let mut lost = |config: String| -> Result<(Vec<String>, usize), String> {
        repo.config = config;
        let mut lost: Vec<String> = repo.lost()?.into_iter().map(str::to_owned).collect();
        lost.sort();
        Ok((lost, repo.unrun()?.len()))
    };
    for off in [
        format!("{config}\n[off]\n\"rust/proptest\" = \"slow\"\n"),
        format!("off = {{ 'rust/proptest' = 'slow' }}\n{config}"),
        format!("off.\"rust/proptest\" = \"slow\"\n{config}"),
        config.replace("\"core\", \"rust\"", "\"core\""),
        config.replace("[rust.proptest]", "[rust.other]"),
    ] {
        assert_eq!(lost(off.clone())?, (all.clone(), modules), "{off}");
    }
    let less = config.replace("\"crates/plush-sewn/**\", ", "");
    let (own, unrun) = lost(less)?;
    let mut sewn = all.clone();
    sewn.retain(|path| path.contains("sewn"));
    assert_eq!((own, unrun), (sewn, PROPERTIES.len() - 1));
    let other = format!("{config}\n[off]\n\"rust/prop\" = \"x\"\n\"local/web\" = \"x\"\n");
    assert_eq!(lost(other)?, (Vec::new(), 0));
    repo.config = config;
    let own = PathBuf::from(".gatekeeper/gates/proptest.toml");
    repo.gates.push((own, String::new()));
    assert_eq!(repo.unrun()?.len(), modules);
    assert_eq!(repo.lost()?.len(), all.len());
    Ok(())
}

#[test]
fn a_law_that_is_off_holds_nothing() -> Checked {
    let mut repo = Repo::here()?;
    let config = repo.config.clone();
    let gates = repo.gates.clone();
    for (law, source) in [
        ("law-frame-compose", "math.rs"),
        ("law-pose-blend", "rig/pose.rs"),
        ("law-leg-drop", "walk/legs.rs"),
    ] {
        let held = [format!("crates/plushspec/src/{source}")];
        for off in [
            format!("{config}\n[off]\n\"local/{law}\" = \"slow\"\n"),
            format!("off = {{ 'local/{law}' = 'slow' }}\n{config}"),
            format!("off.\"local/{law}\" = \"slow\"\n{config}"),
        ] {
            repo.config = off;
            assert_eq!(repo.lost()?, held, "{}", repo.config);
        }
        repo.config.clone_from(&config);
        for other in ["toml.disabled", "toml.bak", "TOML", ""] {
            for (path, _) in &mut repo.gates {
                if path.file_stem().is_some_and(|stem| stem == law) {
                    path.set_extension(other);
                }
            }
            assert_eq!(repo.lost()?, held, "{law}.{other}");
            repo.gates.clone_from(&gates);
        }
        repo.gates
            .retain(|(path, _)| !path.ends_with(format!("{law}.toml")));
        assert_eq!(repo.lost()?, held, "{law} is gone");
        repo.gates.clone_from(&gates);
        assert_eq!(repo.lost()?, [""; 0]);
    }
    Ok(())
}
