use xtask::rust::{Files, code, conditions};

const RUN_HERE: [&str; 2] = ["#[cfg(test)]", "#[cfg(not(target_family = \"wasm\"))]"];

fn holds_a_property(text: &str) -> bool {
    let code = code(text);
    let mut depth = 0_usize;
    let mut random = false;
    let mut own = Vec::new();
    for line in code.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if line.starts_with("#![cfg") {
            return false;
        }
        if depth == 0 {
            let opens = ["proptest! {", "proptest::proptest! {"].contains(&line);
            random = opens && own.is_empty();
        }
        if random && depth == 1 && line.starts_with("fn ") && own == ["#[test]"] {
            return true;
        }
        if line.starts_with("#[") {
            own.push(line);
        } else {
            own.clear();
        }
        depth = (depth + line.matches('{').count()).saturating_sub(line.matches('}').count());
    }
    false
}

pub(crate) fn runs(files: &Files, path: &str) -> bool {
    let conditions = conditions(files, path);
    conditions.is_some_and(|own| own.iter().all(|own| RUN_HERE.contains(own)))
        && files.get(path).is_some_and(|text| holds_a_property(text))
}

#[test]
fn only_a_property_that_a_test_run_reaches_is_counted() {
    let whole = "proptest! {\n    #![proptest_config(config())]\n\n    #[test]\n    fn a(x in 0..1) {\n    }\n}";
    let lead = "fn b() {\n    let c = ['{', '\\'', '\"'];\n    /* { /* */ { */ f::<'_>(\"{ // \\\"\"); // {\n}\n";
    for text in [
        whole.to_owned(),
        format!("{lead}{whole}"),
        format!("proptest::{whole}"),
    ] {
        assert!(holds_a_property(&text), "{text}");
    }
    let test = "#[test]\nfn b() {\n}";
    for text in [
        String::new(),
        "proptest! {}".to_owned(),
        "proptest! {\n    #![proptest_config(config())]\n}".to_owned(),
        format!("proptest! {{}}\n{test}"),
        format!("proptest! {{\n}}\n{test}"),
        whole.replace("#[test]", ""),
        whole.replace("#[test]", "// #[test]"),
        whole.replace("#[test]", "#[test]\n    #[ignore]"),
        whole.replace("#[test]", "#[cfg(any())]\n    #[test]"),
        format!("#[cfg(any())]\n{whole}"),
        format!("#![cfg(any())]\n{whole}"),
        format!("/*\n{whole}\n*/"),
        format!("const X: &str = \"\n{}\n\";", whole.replace('"', "")),
    ] {
        assert!(!holds_a_property(&text), "{text}");
    }
}
