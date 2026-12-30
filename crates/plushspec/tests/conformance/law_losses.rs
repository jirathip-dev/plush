use crate::Checked;
use crate::ledger::{Repo, by_property};
use std::path::PathBuf;

fn change(repo: &mut Repo, path: &str, from: &str, to: &str) {
    let text = repo.files.get(path).map(|text| text.replace(from, to));
    assert_ne!(text.as_ref(), repo.files.get(path), "{path}: no `{from}`");
    repo.files.extend(text.map(|text| (path.to_owned(), text)));
}

fn held(repo: &Repo) -> Checked<Vec<(String, Vec<String>)>> {
    let laws = repo.laws()?;
    let mut held = Vec::new();
    for path in repo.properties() {
        let Some(own) = by_property(path) else {
            continue;
        };
        let mut under = repo.sources.clone();
        under.retain(|path| repo.under(own, path));
        assert!(!under.is_empty(), "{path} is beside no source");
        under.retain(|path| !laws.contains(path));
        held.push((path.to_owned(), under));
    }
    Ok(held)
}

#[test]
fn a_property_that_is_taken_away_is_seen() -> Checked {
    let mut repo = Repo::here()?;
    let whole = repo.files.clone();
    for (i, (path, held)) in held(&repo)?.into_iter().enumerate() {
        let (source, name) = path.split_once("/tests/").ok_or("not beside a source")?;
        let parents =
            ["/tests.rs", ".rs", "/mod.rs", "/lib.rs"].map(|end| format!("{source}{end}"));
        let parent = parents.iter().find(|path| whole.contains_key(*path));
        let parent = parent.ok_or("no parent")?.as_str();
        let item = format!("mod {};", name.trim_end_matches(".rs"));
        let off = format!("#[cfg(any())]\n{item}");
        let bare = format!("// {item}");

        repo.files.remove(&path);
        assert_eq!(repo.lost()?, held, "{path} is gone");
        let each = [
            (parent, item.as_str(), ""),
            (parent, &item, &bare),
            (parent, &item, &off),
            (&path, "#[test]", "#[test]\n#[ignore]"),
            (&path, "#[test]", "// #[test]"),
            (&path, "proptest! {", "#[cfg(any())]\nproptest! {"),
            (&path, "proptest! {", "macro_rules! none {"),
        ];
        let ways = if i == 0 { each.len() } else { 1 };
        for (file, from, to) in each.into_iter().take(ways) {
            repo.files.clone_from(&whole);
            change(&mut repo, file, from, to);
            assert_eq!(repo.lost()?, held, "{file}: {to}");
        }
        repo.files.clone_from(&whole);
    }
    assert_eq!(repo.lost()?, [""; 0]);
    Ok(())
}

#[test]
fn a_property_gate_that_is_off_holds_nothing() -> Checked {
    let mut repo = Repo::here()?;
    let config = repo.config.clone();
    let held = held(&repo)?;
    let mut all: Vec<String> = held.iter().flat_map(|(_, held)| held.clone()).collect();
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
    let mut sewn = all.clone();
    sewn.retain(|path| path.contains("sewn"));
    let runs = held.iter().filter(|(path, _)| path.contains("sewn"));
    assert_eq!(lost(less)?, (sewn, runs.count()));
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
