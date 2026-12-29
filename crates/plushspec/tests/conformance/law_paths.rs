use crate::law_lists::owed;
use crate::ledger::Repo;
use crate::mutant_paths::paid;
use std::error::Error;

#[test]
fn every_source_is_held_by_a_law_or_a_property_or_owed_by_name() -> Result<(), Box<dyn Error>> {
    let repo = Repo::here()?;
    let wrong = repo.lost()?;
    assert!(
        wrong.is_empty(),
        "no law or property that runs holds these, and OWED, the list of what is still to come (#142), only gets shorter:\n{}",
        wrong.join("\n")
    );
    let (left, owed) = (repo.unheld()?, owed());
    let paid = paid(&left, &owed);
    assert!(
        paid.is_empty(),
        "a law or a property holds these, or they are gone, so take them out of OWED: {paid:?}"
    );
    let laws = repo.laws()?;
    let gone: Vec<&String> = laws
        .iter()
        .filter(|own| !repo.files.contains_key(*own))
        .collect();
    assert!(gone.is_empty(), "a law names no source: {gone:?}");
    Ok(())
}

#[test]
fn each_source_still_owed_is_named_alone() -> Result<(), Box<dyn Error>> {
    let repo = Repo::here()?;
    let left = repo.unheld()?;
    let mut folders = owed();
    folders.retain(|path| !left.contains(&path.as_str()));
    assert!(
        folders.is_empty(),
        "a folder hides what is lost in it: {folders:?}"
    );
    Ok(())
}

#[test]
fn a_property_runs_when_any_source_of_its_crate_changes() -> Result<(), Box<dyn Error>> {
    let repo = Repo::here()?;
    let unrun = repo.unrun()?;
    assert!(
        unrun.is_empty(),
        "`rust/proptest` is off, or its paths lack `crates/<crate>/**` for these:\n{}",
        unrun.join("\n")
    );
    let seen = repo.properties().count();
    assert!(seen > 10, "found only {seen} property modules");
    Ok(())
}
