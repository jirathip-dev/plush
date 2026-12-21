use crate::yaml::{self, EMPTY, Node};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

pub(crate) fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn workflows() -> Result<Vec<(PathBuf, String)>, Box<dyn Error>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(repo_root().join(".github/workflows"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "yml" || e == "yaml") {
            let text = fs::read_to_string(&path)?;
            out.push((path, text));
        }
    }
    out.sort();
    Ok(out)
}

fn uses<'a>(node: &'a Node, out: &mut Vec<Option<&'a str>>) {
    match node {
        Node::Map(entries) => {
            for (key, value) in entries {
                if key == "uses" {
                    out.push(value.scalar());
                }
                uses(value, out);
            }
        }
        Node::Seq(items) => items.iter().for_each(|item| uses(item, out)),
        Node::Scalar(_) => {}
    }
}

fn workflow_call(tree: &Node) -> Option<&Node> {
    match tree.get("on")? {
        Node::Scalar(event) => (event == "workflow_call").then_some(EMPTY),
        Node::Seq(events) => events
            .iter()
            .any(|e| e.scalar() == Some("workflow_call"))
            .then_some(EMPTY),
        on @ Node::Map(_) => on
            .get("workflow_call")
            .map(|call| if call.scalar().is_some() { EMPTY } else { call }),
    }
}

fn undeclared(job: &Node, call: &Node) -> Vec<String> {
    let mut out = Vec::new();
    for (block, declared) in [("with", "inputs"), ("secrets", "secrets")] {
        let Some(passed) = job.get(block) else {
            continue;
        };
        if block == "secrets" && passed.scalar() == Some("inherit") {
            continue;
        }
        let known = call.get(declared).unwrap_or(EMPTY).entries();
        if !matches!(passed, Node::Map(_)) {
            out.push(format!("{block} {passed:?} (not a mapping)"));
        }
        for (key, _) in passed.entries() {
            if !known.iter().any(|(k, _)| k == key) {
                out.push(format!("{block} `{key}` (not in workflow_call.{declared})"));
            }
        }
    }
    out
}

type Load<'a> = &'a dyn Fn(&str) -> Result<String, String>;

fn check_job(name: &str, job: &Node, load: Load) -> Result<bool, String> {
    let Some(target) = job.get("uses") else {
        return Ok(false);
    };
    let target = target
        .scalar()
        .ok_or_else(|| format!("{name}: `uses` is not a string"))?;
    let local = target.strip_prefix("./").ok_or_else(|| {
        format!(
            "{name} calls `{target}`, a reusable workflow in another repository, which can vanish"
        )
    })?;
    let called = yaml::parse(&load(local)?).map_err(|e| format!("{local}: {e}"))?;
    let call = workflow_call(&called)
        .ok_or_else(|| format!("{local} has no on.workflow_call; it is not reusable"))?;
    let wrong = undeclared(job, call);
    if wrong.is_empty() {
        Ok(true)
    } else {
        Err(format!("{name} passes {local} {wrong:?}"))
    }
}

fn check_workflow(name: &str, text: &str, load: Load) -> Result<usize, String> {
    let tree = yaml::parse(text).map_err(|e| format!("{name}: {e}"))?;
    let mut found = Vec::new();
    uses(&tree, &mut found);
    for target in found {
        let target = target.ok_or_else(|| format!("{name}: a `uses` is not a string"))?;
        if target.contains(".github/workflows/") && !target.starts_with("./") {
            return Err(format!(
                "{name}: `uses: {target}` calls a reusable workflow in another repository"
            ));
        }
    }
    let mut local_calls = 0;
    for (job, body) in tree.get("jobs").unwrap_or(EMPTY).entries() {
        if check_job(&format!("{name}: job `{job}`"), body, load)? {
            local_calls += 1;
        }
    }
    Ok(local_calls)
}

fn load_from_repo(local: &str) -> Result<String, String> {
    fs::read_to_string(repo_root().join(local)).map_err(|e| format!("{local}: {e}"))
}

#[test]
fn bug_64_workflows_call_only_reusable_workflows_in_this_repo() -> Result<(), Box<dyn Error>> {
    let all = workflows()?;
    assert!(!all.is_empty(), "no workflows found");
    let mut local_calls = 0;
    for (path, text) in &all {
        local_calls += check_workflow(&path.display().to_string(), text, &load_from_repo)?;
    }
    assert!(
        local_calls > 0,
        "ci.yml should call the local gates workflow"
    );
    Ok(())
}

const GATES: &str = "on:\n  workflow_call:\n    inputs:\n      scope:\n        type: string\n    secrets:\n      token:\n        required: false\n";

fn gates(local: &str) -> Result<String, String> {
    (local == "g.yml")
        .then(|| GATES.to_string())
        .ok_or_else(|| format!("{local} is no file"))
}

fn check(ci: &str) -> Result<usize, String> {
    check_workflow("ci.yml", ci, &gates)
}

#[test]
fn bug_64_workflow_call_reads_the_real_declaration() -> Result<(), String> {
    let tree = yaml::parse(GATES)?;
    let call = workflow_call(&tree).ok_or("no workflow_call")?;
    let keys = |k| -> Vec<&str> {
        let entries = call.get(k).unwrap_or(EMPTY).entries();
        entries.iter().map(|(k, _)| k.as_str()).collect()
    };
    assert_eq!(
        (keys("inputs"), keys("secrets")),
        (vec!["scope"], vec!["token"])
    );
    let call_of = |text| yaml::parse(text).map(|t| workflow_call(&t).is_some());
    assert!(!call_of("on:\n  workflow_dispatch: # workflow_call:\n")?);
    assert!(!call_of(
        "on:\n  push:\n# workflow_call:\nworkflow_call:\n"
    )?);
    assert!(call_of("on: [push, workflow_call]\n")?);
    assert!(call_of("\"on\": {workflow_call: {}}\n")?);
    Ok(())
}

#[test]
fn bug_64_each_job_passes_only_what_the_call_declares() -> Result<(), String> {
    let ok = "jobs:\n  gates:\n    uses: ./g.yml\n    with:\n      scope: x\n    secrets:\n      token: y\n  build:\n    steps:\n      - uses: a/b@c # v1\n        with:\n          fetch-depth: 0\n";
    assert_eq!(check(ok)?, 1);
    let quoted = "jobs:\n  gates:\n    \"uses\": \"./g.yml\"\n    with: {\"scope\": x}\n";
    assert_eq!(check(quoted)?, 1);
    let inherit =
        "jobs:\n  gates:\n    uses: './g.yml'\n    with:\n      scope: x\n    secrets: inherit\n";
    assert_eq!(check(inherit)?, 1);
    let swapped =
        "jobs:\n  g:\n    uses: ./g.yml\n    with:\n      token: y\n    secrets:\n      scope: x\n";
    assert!(
        check(swapped).is_err_and(|e| e.contains("with `token`") && e.contains("secrets `scope`"))
    );
    let inline_with = "jobs:\n  g: {uses: ./g.yml, with: {undeclared: value}}\n";
    assert!(check(inline_with).is_err_and(|e| e.contains("with `undeclared`")));
    let inline_secret = "jobs:\n  g:\n    uses: ./g.yml\n    secrets: {unknown: token}\n";
    assert!(check(inline_secret).is_err_and(|e| e.contains("secrets `unknown`")));
    assert!(check("jobs:\n  g:\n    uses: ./gone.yml\n").is_err());
    Ok(())
}

#[test]
fn bug_64_remote_reusable_workflows_fail_in_any_form() {
    let base = "jobs:\n  gates:\n    uses: ./g.yml\n";
    for remote in [
        "  remote: {uses: \"owner/repo/.github/workflows/gone.yml@main\"}\n",
        "  remote:\n    uses: 'owner/repo/.github/workflows/gone.yml@main'\n",
        "  remote:\n    \"uses\": owner/repo/x.yml@main\n",
        "  remote:\n    steps:\n      - {uses: owner/repo/.github/workflows/gone.yml@v1}\n",
    ] {
        let ci = format!("{base}{remote}");
        assert!(
            check(&ci).is_err_and(|e| e.contains("another repository")),
            "{ci}"
        );
    }
    for broken in [
        "jobs:\n  gates:\n    uses: ./g.yml\n    uses: owner/repo/.github/workflows/x.yml@v1\n",
        "jobs:\n  g: {uses: ${{ x }}}\n",
        "jobs:\n  g: &anchor\n    uses: ./g.yml\n",
    ] {
        assert!(check(broken).is_err(), "{broken}");
    }
}

#[test]
fn bug_64_yaml_reads_block_scalars_and_comments() -> Result<(), String> {
    let text =
        "a: >-\n  x: y\n  - z\nb: 'it''s # not a comment' # comment\nc:\n- 1\n- [2, \"3\"]\n";
    let tree = yaml::parse(text)?;
    assert_eq!(tree.get("a").and_then(Node::scalar), Some("x: y\n- z"));
    assert_eq!(
        tree.get("b").and_then(Node::scalar),
        Some("it's # not a comment")
    );
    let nested = Node::Seq(vec![Node::Scalar("2".into()), Node::Scalar("3".into())]);
    let c = Node::Seq(vec![Node::Scalar("1".into()), nested]);
    assert_eq!(tree.get("c"), Some(&c));
    Ok(())
}
