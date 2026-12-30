use super::runnable::runs;
use crate::mutant_paths::{sources, unnamed};
use crate::{Checked, here, repo_root};
use std::path::PathBuf;
use xtask::gates::{CONFIG, Gate, active, gate_files, rust_globs};
use xtask::law_lists::owed;
use xtask::rust::{Files, crate_files};
use xtask::toml::{Value, find, read};

fn by_law(gate: &str) -> Result<Vec<String>, String> {
    let gate = read(gate)?;
    if find(&gate, &["law", "holds"]).is_none() {
        return Ok(Vec::new());
    }
    let fix = find(&gate, &["fix"]).map(Value::texts).unwrap_or_default();
    let words = fix.iter().flat_map(|fix| fix.split([' ', ',', ';']));
    let files = words.filter(|word| word.starts_with("crates/") && word.contains("/src/"));
    let files: Vec<String> = files.map(str::to_owned).collect();
    if files.is_empty() {
        return Err("a law's `fix` names the source it holds".into());
    }
    Ok(files)
}

pub(crate) fn by_property(test: &str) -> Option<&str> {
    let (source, name) = test.split_once("/tests/")?;
    let own =
        (source.contains("/src/") || source.ends_with("/src")) && name.starts_with("property_");
    own.then_some(source)
}

pub(crate) struct Repo {
    pub(crate) config: String,
    pub(crate) gates: Vec<Gate>,
    pub(crate) files: Files,
    pub(crate) sources: Vec<String>,
}

impl Repo {
    pub(crate) fn here() -> Checked<Self> {
        let root = repo_root();
        let files = crate_files(&root)?;
        let mut sources = sources(&root)?;
        sources.retain(|path| files.get(path).is_some_and(|text| text.contains("fn ")));
        Ok(Self {
            config: here(CONFIG)?,
            gates: gate_files(&root)?,
            files,
            sources,
        })
    }

    pub(crate) fn laws(&self) -> Result<Vec<String>, String> {
        let mut laws = Vec::new();
        for (path, gate) in active(&read(&self.config)?, &self.gates) {
            laws.extend(by_law(gate).map_err(|why| format!("{}: {why}", path.display()))?);
        }
        Ok(laws)
    }

    pub(crate) fn properties(&self) -> impl Iterator<Item = &str> {
        let own = |path: &&str| {
            let name = path.rsplit('/').next();
            name.is_some_and(|name| name.starts_with("property_"))
        };
        self.files.keys().map(String::as_str).filter(own)
    }

    pub(crate) fn unrun(&self) -> Result<Vec<&str>, String> {
        let config = read(&self.config)?;
        let globs = rust_globs(&config, &self.gates, "proptest");
        let idle = |path: &&str| {
            let name = path.split('/').nth(1).unwrap_or_default();
            !globs.contains(&format!("crates/{name}/**").as_str())
        };
        Ok(self.properties().filter(idle).collect())
    }

    pub(crate) fn under(&self, own: &str, path: &str) -> bool {
        let owner = |name| self.files.contains_key(&format!("{own}/{name}.rs"));
        let folder = owner("mod") || owner("lib");
        let rest = path.strip_prefix(own);
        rest.is_some_and(|rest| {
            [".rs", "/mod.rs", "/lib.rs"].contains(&rest) || (!folder && rest.starts_with('/'))
        })
    }

    pub(crate) fn unheld(&self) -> Result<Vec<&str>, String> {
        let laws = self.laws()?;
        let unrun = self.unrun()?;
        let run = |path: &&str| !unrun.contains(path) && runs(&self.files, path);
        let tested = self.properties().filter(run).filter_map(by_property);
        let tested: Vec<&str> = tested.collect();
        let held = |path: &str| {
            laws.iter().any(|own| own == path) || tested.iter().any(|own| self.under(own, path))
        };
        let left = self.sources.iter().map(String::as_str);
        Ok(left.filter(|path| !held(path)).collect())
    }

    pub(crate) fn lost(&self) -> Result<Vec<&str>, String> {
        Ok(unnamed(&self.unheld()?, &owed()))
    }
}

#[test]
fn a_source_that_nothing_holds_is_seen() -> Checked {
    let law = "about = \"L1: x\"\nfix = \"fix a or b in crates/a/src/one.rs\"\n[law]\nholds = [\"crates/a/src/proofs.rs\"]";
    assert_eq!(by_law(law)?, ["crates/a/src/one.rs"]);
    assert_eq!(by_law(&law.replace("[law]", "[other]"))?, [""; 0]);
    assert!(by_law(&law.replace("crates/a/src/one.rs", "it")).is_err());
    let property = "proptest! {\n    #[test]\n    fn a(x in 0..1) {\n    }\n}";
    let files = [
        ("crates/a/src/form/solid.rs", "#[cfg(test)]\nmod tests;"),
        ("crates/a/src/form/solid/tests.rs", "mod property_solid;"),
        ("crates/a/src/form/solid/tests/property_solid.rs", property),
        ("crates/a/src/form/tape.rs", "#[cfg(test)]\nmod tests;"),
        ("crates/a/src/form/tape/tests.rs", "mod sizes;"),
        ("crates/a/src/form/tape/tests/sizes.rs", property),
        ("crates/a/src/toy/mod.rs", "#[cfg(test)]\nmod tests;"),
        ("crates/a/src/toy/tests.rs", "mod property_toy;"),
        ("crates/a/src/toy/tests/property_toy.rs", property),
        ("crates/a/tests/all/property_walk.rs", property),
    ];
    let sources = [
        "crates/a/src/one.rs",
        "crates/a/src/form/solid.rs",
        "crates/a/src/form/solid/deep.rs",
        "crates/a/src/form/solids.rs",
        "crates/a/src/form/tape.rs",
        "crates/a/src/toy/mod.rs",
        "crates/a/src/toy/walk.rs",
    ];
    let config = "packs = [\"rust\"]\n[rust.proptest]\npaths = [\"crates/a/**\"]";
    let repo = Repo {
        config: config.to_owned(),
        gates: vec![(PathBuf::from("law-one.toml"), law.to_owned())],
        files: Files::from(files.map(|(path, text)| (path.to_owned(), text.to_owned()))),
        sources: sources.map(str::to_owned).to_vec(),
    };
    let wanted = ["form/solids", "form/tape", "toy/walk"];
    let wanted = wanted.map(|own| format!("crates/a/src/{own}.rs"));
    assert_eq!(repo.unheld()?, wanted);
    assert_eq!(repo.lost()?, wanted);
    Ok(())
}
