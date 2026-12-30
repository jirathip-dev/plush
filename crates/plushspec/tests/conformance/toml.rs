use xtask::toml::{Value, find, read};

#[test]
fn every_spelling_of_a_setting_is_read_alike() {
    for text in [
        "[off]\n\"rust/mutants\" = \"why\"",
        "[ 'off' ] # a table\n\n  'rust/mutants'='why' # so",
        "off.\"rust/mutants\" = \"why\"",
        "off . 'rust\\u002fmutants' = \"why\"\noff.\"rust\\u002Fmutants\" = \"\\u0077hy\"",
        "off = { \"rust/mutants\" = 'why' }",
        "off = {\n  # so\n  \"rust/mutants\" = 'why',\n}",
        "[[off]]\r\n\"rust/mutants\" = \"why\"\r\n",
    ] {
        let read = read(text).unwrap_or_default();
        let found = find(&read, &["off", "rust/mutants"]);
        assert_eq!(found.map(Value::texts), Some(vec!["why"]), "{text}");
    }
}

#[test]
fn values_of_every_kind_are_read() -> Result<(), String> {
    let entries = read("a = -1.5\nb = [ 'x#', [\"y\"], # z\n true, ]\n[c]\nd = {}\ne = []")?;
    let bare = |text: &str| Value::Bare(text.to_owned());
    assert_eq!(find(&entries, &["a"]), Some(&bare("-1.5")));
    let b = find(&entries, &["b"]).ok_or("no b")?;
    assert_eq!(b.texts(), ["x#", "y"]);
    assert_eq!(find(&entries, &["c", "e"]), Some(&Value::List(Vec::new())));
    assert_eq!(entries.len(), 3);
    Ok(())
}

#[test]
fn what_is_not_understood_is_refused() {
    for text in [
        "a",
        "a = ",
        "a = 1 b = 2",
        "a = \"x",
        "a = \"x\ny\"",
        "a = \"\"\"x\"\"\"",
        "a = '''x'''",
        "a = \"\\q\"",
        "a = \"\\ud800\"",
        "a = [1 2]",
        "a = [1",
        "a = { b = 1",
        "[a",
        "[[a]",
        "[a] b = 1",
        "= 1",
        "a. = 1",
    ] {
        assert!(read(text).is_err(), "{text}");
    }
}
