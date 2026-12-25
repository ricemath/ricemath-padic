//! Every function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both places is an error.

/// Documented names that have no reference rows, with the reason. None of them may be called
/// checked against reference values on a page.
const NOT_IN_REPORT: [(&str, &str); 7] = [
    (
        "new",
        "constructor of `Padic`; checked by properties and unit tests, no reference rows",
    ),
    (
        "zero",
        "constructor of `Padic`; checked by properties and unit tests, no reference rows",
    ),
    (
        "prime",
        "accessor of `Padic`; returns a stored field, no reference rows",
    ),
    (
        "unit",
        "accessor of `Padic`; returns a stored field, no reference rows",
    ),
    (
        "precision",
        "accessor of `Padic`; returns a stored field, no reference rows",
    ),
    (
        "absolute_precision",
        "accessor of `Padic`; derived from two fields, no reference rows",
    ),
    (
        "is_zero",
        "accessor of `Padic`; a property check, no reference rows",
    ),
];

/// The names of the `### name` headings that are one identifier.
fn documented() -> Vec<String> {
    let text = include_str!("../docs/pages/functions.md");
    let mut names: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::trim)
        .filter(|n| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The keys of the report: a line `  "name": {`.
fn reported() -> Vec<String> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix('"'))
        .filter_map(|l| l.split_once("\": {"))
        .map(|(name, _)| name.to_string())
        .collect()
}

/// Given the documented functions, when each is looked up, then it is in the report or in
/// `NOT_IN_REPORT`.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let report = reported();
    let missing: Vec<String> = documented()
        .into_iter()
        .filter(|n| !report.contains(n) && !NOT_IN_REPORT.iter().any(|(m, _)| m == n))
        .collect();
    assert!(
        missing.is_empty(),
        "neither in the report nor in NOT_IN_REPORT: {missing:?}"
    );
}

/// A name in `NOT_IN_REPORT` that is in the report too is an error; each entry has a reason
/// and is a documented function.
#[test]
fn not_in_report_names_are_not_reported_and_have_reasons() {
    let (report, docs) = (reported(), documented());
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.iter().any(|r| r == name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(!reason.is_empty(), "{name}: no reason");
        assert!(
            docs.iter().any(|d| d == name),
            "{name} has no section in functions.md"
        );
    }
}

/// The matching logic fails for a documented name that is in neither place.
#[test]
fn a_missing_name_is_detected() {
    let report = reported();
    let ghost = "ghost_function".to_string();
    assert!(!report.contains(&ghost) && !NOT_IN_REPORT.iter().any(|(m, _)| *m == ghost));
    assert!(
        report.len() >= 46,
        "the report has {} entries",
        report.len()
    );
}
