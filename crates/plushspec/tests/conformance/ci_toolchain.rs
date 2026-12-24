use crate::ci_workflows::repo_root;
use crate::yaml_flow::{quoted, strip_comment};
use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

fn version(text: &str) -> Result<Vec<u32>, Box<dyn Error>> {
    let mut parts = text
        .split('.')
        .map(str::parse)
        .collect::<Result<Vec<u32>, _>>()?;
    parts.resize(parts.len().max(3), 0);
    Ok(parts)
}

fn toml_key(raw: &str) -> Result<String, String> {
    let mut parts = Vec::new();
    for part in raw.split('.') {
        let part = part.trim();
        parts.push(if part.starts_with(['"', '\'']) {
            quoted(part)?.0
        } else {
            part.to_string()
        });
    }
    Ok(parts.join("."))
}

fn toml_string(text: &str, wanted: &str) -> Result<Option<String>, String> {
    let mut table = String::new();
    for line in text.lines() {
        let line = strip_comment(line).trim();
        if let Some(header) = line.strip_prefix('[') {
            table = toml_key(header.trim_end_matches(']'))?;
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = toml_key(key)?;
        let full = if table.is_empty() {
            key
        } else {
            format!("{table}.{key}")
        };
        if full == wanted {
            return Ok(Some(quoted(value.trim())?.0));
        }
    }
    Ok(None)
}

pub(crate) fn packages(manifest: &Path) -> Result<Vec<Value>, Box<dyn Error>> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--no-deps",
            "--offline",
            "--format-version",
            "1",
        ])
        .arg("--manifest-path")
        .arg(manifest)
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into());
    }
    let meta: Value = serde_json::from_slice(&out.stdout)?;
    let packages = meta.get("packages").and_then(Value::as_array);
    Ok(packages.ok_or("no packages")?.clone())
}

fn rust_versions(manifest: &Path) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    Ok(packages(manifest)?
        .iter()
        .filter_map(|p| {
            let wanted = p.get("rust_version")?.as_str()?;
            Some((
                p.get("manifest_path")?.as_str()?.to_string(),
                wanted.to_string(),
            ))
        })
        .collect())
}

#[test]
fn bug_64_pinned_toolchain_satisfies_every_rust_version() -> Result<(), Box<dyn Error>> {
    let root = repo_root();
    let toolchain = fs::read_to_string(root.join("rust-toolchain.toml"))?;
    let channel = toml_string(&toolchain, "toolchain.channel")?
        .ok_or("rust-toolchain.toml has no toolchain.channel")?;
    let pinned = version(&channel)?;
    let found = rust_versions(&root.join("Cargo.toml"))?;
    assert!(!found.is_empty(), "no rust-version found to check");
    for (manifest, wanted) in &found {
        assert!(
            pinned >= version(wanted)?,
            "{manifest}: rust-version {wanted} is newer than the pinned toolchain {channel}"
        );
    }
    Ok(())
}

#[test]
fn bug_64_toolchain_reads_every_toml_spelling() -> Result<(), Box<dyn Error>> {
    for text in [
        "[toolchain]\nchannel = \"1.100.1\"\n",
        "[toolchain]\n\"channel\" = '1.100.1' # pinned\n",
        "[ \"toolchain\" ]\nchannel=\"1.100.1\"\n",
        "toolchain.channel = \"1.100.1\"\n",
    ] {
        assert_eq!(
            toml_string(text, "toolchain.channel")?.as_deref(),
            Some("1.100.1"),
            "{text}"
        );
    }
    assert!(toml_string("[toolchain]\nchannel = stable\n", "toolchain.channel").is_err());
    assert!(version("1.100")? >= version("1.100.0")?);
    assert!(version("1.100.1")? < version("1.101")?);
    Ok(())
}

#[test]
fn bug_64_rust_version_is_read_with_quoted_keys() -> Result<(), Box<dyn Error>> {
    let dir = std::env::temp_dir().join(format!("plush-bug-64-{}", std::process::id()));
    fs::create_dir_all(dir.join("src"))?;
    fs::write(dir.join("src/lib.rs"), "")?;
    let manifest = dir.join("Cargo.toml");
    let package = "[package]\nname = \"probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n";
    fs::write(
        &manifest,
        format!("{package}\"rust-version\" = \"1.101\"\n[workspace]\n"),
    )?;
    let found = rust_versions(&manifest);
    fs::remove_dir_all(&dir)?;
    let wanted: Vec<String> = found?.into_iter().map(|(_, v)| v).collect();
    assert_eq!(wanted, ["1.101"]);
    assert!(version("1.100.1")? < version("1.101")?);
    Ok(())
}
