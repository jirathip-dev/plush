use crate::ledger::Repo;
use crate::mutant_paths::paid;
use crate::{Checked, none};
use xtask::law_lists::owed;

#[test]
fn every_source_is_held_by_a_law_or_a_property_or_owed_by_name() -> Checked {
    let repo = Repo::here()?;
    let why = "no law or property that runs holds these, and OWED, the list of what is still to come (#142), only gets shorter";
    none(&repo.lost()?, why);
    let (left, owed) = (repo.unheld()?, owed());
    let why = "a law or a property holds these, or they are gone, so take them out of OWED";
    none(&paid(&left, &owed), why);
    let mut gone = repo.laws()?;
    gone.retain(|own| !repo.files.contains_key(own));
    none(&gone, "a law names no source");
    Ok(())
}

#[test]
fn each_source_still_owed_is_named_alone() -> Checked {
    let repo = Repo::here()?;
    let left = repo.unheld()?;
    let mut folders = owed();
    folders.retain(|path| !left.contains(&path.as_str()));
    none(&folders, "a folder hides what is lost in it");
    Ok(())
}

#[test]
fn a_property_runs_when_any_source_of_its_crate_changes() -> Checked {
    let repo = Repo::here()?;
    let why = "`rust/proptest` is off, or its paths lack `crates/<crate>/**` for these";
    none(&repo.unrun()?, why);
    let seen = repo.properties().count();
    assert!(seen > 10, "found only {seen} property modules");
    Ok(())
}
