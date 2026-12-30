use crate::{Checked, here, repo_root};
use std::fs;
use std::path::Path;
use std::process::Command;
use xtask::toml::{Value, find, read};

const CHANNEL: [&str; 2] = ["toolchain", "channel"];

fn version(text: &str) -> Checked<Vec<u32>> {
    let parts = text.split('.').map(str::parse);
    let mut parts = parts.collect::<Result<Vec<u32>, _>>()?;
    parts.resize(parts.len().max(3), 0);
    Ok(parts)
}

fn toml_string(text: &str, wanted: [&str; 2]) -> Result<Option<String>, String> {
    match find(&read(text)?, &wanted) {
        Some(Value::Text(text)) => Ok(Some(text.clone())),
        Some(other) => Err(format!("{wanted:?} is no text: {other:?}")),
        None => Ok(None),
    }
}

pub(crate) fn packages(manifest: &Path) -> Checked<Vec<serde_json::Value>> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let args = "metadata --no-deps --offline --format-version 1 --manifest-path";
    let mut run = Command::new(cargo);
    let out = run.args(args.split(' ')).arg(manifest).output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into());
    }
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    let packages = meta.get("packages").and_then(|own| own.as_array());
    Ok(packages.ok_or("no packages")?.clone())
}

fn rust_versions(manifest: &Path) -> Checked<Vec<(String, String)>> {
    let own = |package: &serde_json::Value| {
        let told = |key: &str| Some(package.get(key)?.as_str()?.to_owned());
        Some((told("manifest_path")?, told("rust_version")?))
    };
    Ok(packages(manifest)?.iter().filter_map(own).collect())
}

#[test]
fn bug_64_pinned_toolchain_satisfies_every_rust_version() -> Checked {
    let channel = toml_string(&here("rust-toolchain.toml")?, CHANNEL)?;
    let channel = channel.ok_or("rust-toolchain.toml has no toolchain.channel")?;
    let pinned = version(&channel)?;
    let found = rust_versions(&repo_root().join("Cargo.toml"))?;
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
fn bug_64_toolchain_reads_every_toml_spelling() -> Checked {
    for text in [
        "[toolchain]\nchannel = \"1.100.1\"\n",
        "[toolchain]\n\"channel\" = '1.100.1' # pinned\n",
        "[ \"toolchain\" ]\nchannel=\"1.100.1\"\n",
        "toolchain.channel = \"1.100.1\"\n",
    ] {
        let read = toml_string(text, CHANNEL)?;
        assert_eq!(read.as_deref(), Some("1.100.1"), "{text}");
    }
    assert!(toml_string("[toolchain]\nchannel = stable\n", CHANNEL).is_err());
    assert!(version("1.100")? >= version("1.100.0")?);
    assert!(version("1.100.1")? < version("1.101")?);
    Ok(())
}

#[test]
fn bug_64_rust_version_is_read_with_quoted_keys() -> Checked {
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
