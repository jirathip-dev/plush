use super::runnable::{Files, code, conditions, crate_files, declared};
use crate::ci_workflows::repo_root;
use crate::toml::read;
use std::error::Error;
use std::fs;

fn condition(manifest: &str) -> Result<Option<String>, String> {
    let entries = read(manifest)?;
    let own = entries.iter().find_map(|(key, _)| match key.as_slice() {
        [target, when, kind, name, ..]
            if target == "target" && kind == "dev-dependencies" && name == "proptest" =>
        {
            Some(format!("#[{when}]"))
        }
        _ => None,
    });
    Ok(own)
}

fn in_a_test_target<'a>(files: &'a Files, path: &str) -> Option<Vec<&'a str>> {
    let (folder, module) = path.strip_suffix(".rs")?.rsplit_once('/')?;
    declared(files.get(&format!("{folder}/main.rs"))?, module)
}

fn beside(path: &str, way: &str) -> String {
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop();
    for part in way.split('/') {
        if part == ".." {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    parts.join("/")
}

fn borrowed<'a>(path: &str, text: &'a str) -> Vec<(String, Option<Vec<&'a str>>)> {
    let ways = text.lines().filter_map(|line| {
        let way = line.trim().strip_prefix("#[path = \"")?;
        way.strip_suffix("\"]")
    });
    let found = ways.map(|way| {
        let name = way.rsplit('/').next().unwrap_or(way);
        let module = name.strip_suffix(".rs").unwrap_or(name);
        (beside(path, way), declared(text, module))
    });
    found.collect()
}

fn unguarded(files: &Files, folder: &str, when: &str) -> Vec<String> {
    let needs = |path: &str| {
        let text = files.get(path);
        text.is_some_and(|text| code(text).contains("proptest"))
    };
    let guarded = |own: Option<Vec<&str>>| own.is_some_and(|own| own.contains(&when));
    let mut wrong = Vec::new();
    for (path, text) in files.iter().filter(|(path, _)| path.starts_with(folder)) {
        let own = conditions(files, path).or_else(|| in_a_test_target(files, path));
        if needs(path) && !guarded(own) {
            wrong.push(path.clone());
        }
        let borrowed = borrowed(path, text).into_iter();
        let bare = borrowed.filter(|(from, own)| needs(from) && !guarded(own.clone()));
        wrong.extend(bare.map(|(from, _)| format!("{from} in {path}")));
    }
    wrong
}

#[test]
fn a_module_that_needs_proptest_is_built_only_where_it_is() -> Result<(), Box<dyn Error>> {
    let root = repo_root();
    let files = crate_files(&root)?;
    let mut seen = Vec::new();
    for entry in fs::read_dir(root.join("crates"))? {
        let folder = entry?.path();
        let manifest = fs::read_to_string(folder.join("Cargo.toml"))?;
        let Some(when) = condition(&manifest)? else {
            continue;
        };
        let folder = format!("{}/", folder.strip_prefix(&root)?.display());
        let wrong = unguarded(&files, &folder, &when);
        assert!(
            wrong.is_empty(),
            "proptest is not there for every target: put `{when}` on the `mod` of these\n{}",
            wrong.join("\n")
        );
        seen.push(folder);
    }
    seen.sort();
    assert_eq!(seen, ["crates/plush-loom/", "crates/plush-sewn/"]);
    Ok(())
}

#[test]
fn a_module_that_a_target_cannot_build_is_seen() -> Result<(), String> {
    let manifest = "[target.'cfg(unix)'.dev-dependencies]\nproptest = { version = \"1\" }";
    let when = condition(manifest)?.ok_or("no condition")?;
    assert_eq!(when, "#[cfg(unix)]");
    assert_eq!(condition("[dev-dependencies]\nproptest = \"1\"")?, None);
    let tests =
        "#[cfg(unix)]\npub(crate) mod any;\nmod property_a;\n#[cfg(windows)]\nmod b;\nmod c;";
    let files = [
        ("crates/a/src/a.rs", "#[cfg(test)]\nmod tests;"),
        ("crates/a/src/a/tests.rs", tests),
        ("crates/a/src/a/tests/any.rs", "use proptest::prelude::*;"),
        (
            "crates/a/src/a/tests/property_a.rs",
            "use proptest::prelude::*;",
        ),
        ("crates/a/src/a/tests/b.rs", "proptest::proptest! {}"),
        (
            "crates/a/src/a/tests/c.rs",
            "// proptest\nlet x = \"proptest\";",
        ),
        ("crates/a/src/lone.rs", "use proptest::prelude::*;"),
        ("crates/b/src/other.rs", "use proptest::prelude::*;"),
    ];
    let files = files.map(|(path, text)| (path.to_owned(), text.to_owned()));
    let wanted = [
        "crates/a/src/a/tests/b.rs",
        "crates/a/src/a/tests/property_a.rs",
        "crates/a/src/lone.rs",
    ];
    assert_eq!(unguarded(&Files::from(files), "crates/a/", &when), wanted);
    Ok(())
}

#[test]
fn a_test_target_that_a_target_cannot_build_is_seen() {
    let when = "#[cfg(unix)]";
    let main = "#[path = \"../../../b/tests/any.rs\"]\nmod any;\nmod plain;\nmod property_a;";
    let property = "crates/a/tests/a/property_a.rs";
    let wrong = |main: &str| {
        let files = [
            ("crates/a/tests/a/main.rs", main),
            ("crates/a/tests/a/plain.rs", "fn a() {}"),
            (property, "use proptest::prelude::*;"),
            ("crates/b/tests/any.rs", "use proptest::prelude::*;"),
        ];
        let files = files.map(|(path, text)| (path.to_owned(), text.to_owned()));
        unguarded(&Files::from(files), "crates/a/", when)
    };
    let any = "crates/b/tests/any.rs in crates/a/tests/a/main.rs";
    assert_eq!(wrong(main), [any, property]);
    let shared = main.replace("#[path", "#[cfg(unix)]\n#[path");
    assert_eq!(wrong(&shared), [property]);
    let own = main.replace("mod property_a", "#[cfg(unix)]\nmod property_a");
    assert_eq!(wrong(&own), [any]);
    let both = shared.replace("mod property_a", "#[cfg(unix)]\nmod property_a");
    assert_eq!(wrong(&both), [""; 0]);
}
