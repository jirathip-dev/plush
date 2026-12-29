use crate::ci_workflows::repo_root;
use crate::doctests::rust_files;
use crate::mutant_lists::{OWED, WEEKLY};
use crate::mutant_runs::judged;
use crate::toml::{Entry, Value, find, read};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

const CONFIG: &str = ".gatekeeper/config.toml";

const GLOB: [char; 7] = ['*', '?', '[', ']', '{', '}', '\\'];

fn on(config: &[Entry], gate: &str) -> bool {
    !config
        .iter()
        .any(|(key, _)| key.starts_with(&["off".to_owned(), gate.to_owned()]))
}

fn start(glob: &str) -> Result<String, String> {
    let folder = glob.strip_suffix("/**").map(|folder| format!("{folder}/"));
    let file = Path::new(glob).extension().is_some_and(|kind| kind == "rs");
    let start = folder.or_else(|| file.then(|| glob.to_owned()));
    let plain = |start: &String| start.contains('/') && !start.contains(GLOB);
    start.filter(plain).ok_or_else(|| {
        format!("`{glob}`: only `<folder>/**` and one file's whole path are known to judge all they name")
    })
}

fn weekly(config: &[Entry]) -> Result<Vec<String>, String> {
    let packs = find(config, &["packs"]).map(Value::texts);
    if !packs.unwrap_or_default().contains(&"rust") || !on(config, "rust/mutants") {
        return Ok(Vec::new());
    }
    let globs = find(config, &["rust", "mutants", "paths"]).map(Value::texts);
    globs.unwrap_or_default().into_iter().map(start).collect()
}

fn judged_by_all(config: &str, files: &[(PathBuf, String)]) -> Result<Vec<String>, String> {
    let config = read(config)?;
    let stem = |path: &Path| Some(path.file_stem()?.to_str()?.to_owned());
    let toml = |path: &Path| path.extension().is_some_and(|kind| kind == "toml");
    let gates = files.iter().filter(|(path, _)| toml(path));
    let replaced = gates
        .clone()
        .any(|(path, _)| stem(path).as_deref() == Some("mutants"));
    let mut all = if replaced {
        Vec::new()
    } else {
        weekly(&config)?
    };
    let on = |path: &Path| stem(path).is_some_and(|name| on(&config, &format!("local/{name}")));
    for (path, gate) in gates.filter(|(path, _)| on(path)) {
        let parts = judged(gate).map_err(|why| format!("{}: {why}", path.display()))?;
        all.extend(parts);
    }
    Ok(all)
}

fn unjudged<'a>(sources: &'a [String], gates: &[String]) -> Vec<&'a str> {
    let under = |path: &str| gates.iter().any(|start| path.starts_with(start.as_str()));
    let left = sources.iter().map(String::as_str);
    left.filter(|path| !under(path)).collect()
}

fn unnamed<'a>(left: &[&'a str], owed: &[&str]) -> Vec<&'a str> {
    let known = |path: &str| owed.iter().any(|start| path.starts_with(start));
    left.iter().copied().filter(|path| !known(path)).collect()
}

fn paid<'a>(left: &[&str], owed: &[&'a str]) -> Vec<&'a str> {
    let idle = |start: &&str| !left.iter().any(|path| path.starts_with(start));
    owed.iter().copied().filter(idle).collect()
}

fn gate_files(root: &Path) -> Result<Vec<(PathBuf, String)>, Box<dyn Error>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root.join(".gatekeeper/gates"))? {
        let path = entry?.path();
        let text = fs::read_to_string(&path)?;
        files.push((path, text));
    }
    Ok(files)
}

fn proof(path: &str) -> bool {
    let inside = path.strip_prefix("crates/plushspec/src/");
    inside.is_some_and(|path| path.starts_with("proofs/") || path.ends_with("/proofs.rs"))
}

fn sources(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut sources = Vec::new();
    for path in rust_files(&root.join("crates"))? {
        let path = path.strip_prefix(root)?.display().to_string();
        let test = path.ends_with("/tests.rs") || path.contains("/tests/");
        if path.contains("/src/") && !test && !proof(&path) {
            sources.push(path);
        }
    }
    assert!(sources.len() > 100, "found only {} sources", sources.len());
    Ok(sources)
}

#[test]
fn every_source_is_judged_by_a_mutant_gate_or_owed_by_name() -> Result<(), Box<dyn Error>> {
    let root = repo_root();
    let config = fs::read_to_string(root.join(CONFIG))?;
    let gates = judged_by_all(&config, &gate_files(&root)?)?;
    let sources = sources(&root)?;
    let left = unjudged(&sources, &gates);
    let wrong = unnamed(&left, &OWED);
    assert!(
        wrong.is_empty(),
        "no mutant gate judges these, and OWED, the list of what is still to come (#159), only gets shorter:\n{}",
        wrong.join("\n")
    );
    let paid = paid(&left, &OWED);
    assert!(
        paid.is_empty(),
        "a gate judges all of these, so take them out of OWED: {paid:?}"
    );
    Ok(())
}

#[test]
fn a_source_that_no_gate_judges_is_seen() -> Result<(), String> {
    let base = "packs = [\"rust\"]\n[rust.mutants]\npaths = [\n  \"crates/a/src/**\",\n  \"crates/b/src/one.rs\",\n]\ncap_secs = 9\n\n[x]\nlist = [\"crates/z\"]";
    let mut gates = weekly(&read(base)?)?;
    assert_eq!(gates, ["crates/a/src/", "crates/b/src/one.rs"]);
    gates.extend(judged(
        "about = \"x\"\nrun = \"ci/mutants --jobs 4 c d/toy/\"",
    )?);
    assert_eq!(judged("run = \"cargo test\"")?, [""; 0]);
    let sources = [
        "crates/a/src/lib.rs",
        "crates/b/src/one.rs",
        "crates/b/src/two.rs",
        "crates/c/src/deep/own.rs",
        "crates/d/src/toy/walk.rs",
        "crates/d/src/cloth.rs",
    ];
    let sources = sources.map(str::to_owned);
    let left = unjudged(&sources, &gates);
    assert_eq!(left, ["crates/b/src/two.rs", "crates/d/src/cloth.rs"]);
    let owed = ["crates/a/src/", "crates/d/src/"];
    assert_eq!(unnamed(&left, &owed), ["crates/b/src/two.rs"]);
    assert_eq!(paid(&left, &owed), ["crates/a/src/"]);
    Ok(())
}

fn only_these_are_missed(
    sources: &[String],
    config: &str,
    files: &[(PathBuf, String)],
    starts: &[&str],
) -> Result<bool, String> {
    let gates = judged_by_all(config, files)?;
    let left = unjudged(sources, &gates);
    let wrong = unnamed(&left, &OWED);
    let each = paid(&wrong, starts).is_empty();
    Ok(!wrong.is_empty() && each && unnamed(&wrong, starts).is_empty())
}

#[test]
fn a_path_taken_out_of_the_weekly_gate_is_seen() -> Result<(), Box<dyn Error>> {
    let root = repo_root();
    let config = fs::read_to_string(root.join(CONFIG))?;
    let files = gate_files(&root)?;
    let sources = sources(&root)?;
    let without = |config: &str, start: &str| {
        let glob = if start.ends_with('/') { "**" } else { "" };
        let less = config.replace(&format!("\"{start}{glob}\","), "");
        assert_ne!(less, config, "{start}");
        less
    };
    for start in WEEKLY {
        let less = without(&config, start);
        assert!(
            only_these_are_missed(&sources, &less, &files, &[start])?,
            "{start}"
        );
    }
    let loom = WEEKLY.map(|start| start.starts_with("crates/plush-loom/").then_some(start));
    let loom: Vec<&str> = loom.into_iter().flatten().collect();
    let less = loom
        .iter()
        .fold(config, |less, start| without(&less, start));
    assert!(only_these_are_missed(&sources, &less, &files, &loom)?);
    Ok(())
}

#[test]
fn a_gate_that_gatekeeper_turns_off_leaves_its_sources_unjudged() -> Result<(), Box<dyn Error>> {
    let root = repo_root();
    let config = fs::read_to_string(root.join(CONFIG))?;
    let mut files = gate_files(&root)?;
    let sources = sources(&root)?;
    let missed = |config: &str, files: &[(PathBuf, String)], starts: &[&str]| {
        only_these_are_missed(&sources, config, files, starts)
    };
    for (gate, starts) in [
        ("rust/mutants", &WEEKLY[..]),
        ("local/mutants-sewn", &["crates/plush-sewn/src/"]),
    ] {
        for off in [
            format!("{config}\n[off]\n\"{gate}\" = \"slow\"\n"),
            format!("off = {{ '{gate}' = 'slow' }}\n{config}"),
            format!("off.\"{gate}\" = \"slow\"\n{config}"),
        ] {
            assert!(missed(&off, &files, starts)?, "{gate}: {off}");
        }
    }
    let core = config.replace("\"core\", \"rust\"", "\"core\"");
    assert!(missed(&core, &files, &WEEKLY)?, "{core}");
    let other = format!("{config}\n[off]\n\"rust/mutant\" = \"x\"\n\"local/web\" = \"x\"\n");
    assert!(!missed(&other, &files, &[""])?, "{other}");
    files.push((root.join(".gatekeeper/gates/mutants.toml"), String::new()));
    assert!(missed(&config, &files, &WEEKLY)?);
    Ok(())
}

#[test]
fn a_glob_that_judges_less_than_it_seems_is_refused() -> Result<(), Box<dyn Error>> {
    let config = fs::read_to_string(repo_root().join(CONFIG))?;
    let whole = "\"crates/plushspec/src/**\"";
    assert!(config.contains(whole), "{config}");
    assert_eq!(weekly(&read(&config)?)?, WEEKLY);
    for glob in [
        "crates/plushspec/src/*",
        "crates/plushspec/src/***",
        "crates/plushspec/src**",
        "crates/plushspec/src/*.rs",
        "crates/plushspec/src/**/*.rs",
        "crates/plushspec/src/*/**",
        "crates/plushspec/src/w?lk.rs",
        "crates/plushspec/src/{rig,sdf}.rs",
        "crates/plushspec/src/[a-z]/**",
        "crates/plushspec/src/",
        "crates/plushspec/src",
        "lib.rs",
        "**",
        "",
    ] {
        let changed = config.replace(whole, &format!("'{glob}'"));
        assert!(weekly(&read(&changed)?).is_err(), "{glob}");
    }
    Ok(())
}

#[test]
fn a_gate_that_is_off_or_judges_only_some_mutants_covers_nothing() -> Result<(), String> {
    let run = |args: &str| format!("about = \"x\"\nrun = \"ci/mutants {args}\"\n");
    let file = |name: &str| (PathBuf::from(name), run("a/form"));
    let off = ["a.toml.disabled", "a.toml.bak", "a.TOML", ".toml", "a"].map(file);
    assert_eq!(judged_by_all("", &off)?, [""; 0]);
    assert_eq!(judged_by_all("", &[file("a.toml")])?, ["crates/a/src/form"]);
    let hidden = format!(
        "fix = \"\"\"\n{}\"\"\"\n{}",
        run("a/form a/count"),
        run("a/form")
    );
    let unread = judged_by_all("", &[(PathBuf::from("a.toml"), hidden)]);
    assert!(unread.is_err_and(|why| why.starts_with("a.toml: ")));

    for whole in [
        "a/form",
        "--unit a/form",
        "--jobs 4 a/form",
        "a/form --unit",
    ] {
        assert_eq!(judged(&run(whole))?, ["crates/a/src/form"], "{whole}");
    }
    let some = [
        "--only sum a/form",
        "--only=sum a/form",
        "--on sum a/form",
        "a/form --only sum",
        "--unknown a/form",
        "a/form || true",
        "a/form; true",
        "a/form # b",
        "$PARTS",
    ];
    for some in some {
        assert_eq!(judged(&run(some))?, [""; 0], "{some}");
    }
    assert_eq!(judged("# run = \"ci/mutants a/form\"")?, [""; 0]);
    let base = "packs = ['rust']\n[rust.mutants]\ncap_secs = 9\npaths = [\n  \"crates/a/src/**\", # \"crates/c/src/**\"\n  # \"crates/b/src/**\",\n]";
    assert_eq!(weekly(&read(base)?)?, ["crates/a/src/"]);
    let other = base.replace("[rust.", "[rest.");
    assert_eq!(weekly(&read(&other)?)?, [""; 0]);
    Ok(())
}
