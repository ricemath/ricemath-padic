//! README.md is the crate page on crates.io: it is for users of the crate only.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> usize {
    README
        .lines()
        .position(|line| line == heading)
        .unwrap_or_else(|| panic!("README has no heading {heading}"))
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name only.
    assert_eq!(README.lines().next(), Some("# ricemath-padic"));
}

#[test]
fn readme_install_example_and_citations_are_in_order() {
    // Given the README, when the headings are read, then Install, Example and Citations follow.
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install < example, "## Install must come before ## Example");
    assert!(
        example < citations,
        "## Example must come before ## Citations and licence"
    );
    assert!(README.contains("cargo add ricemath-padic"));
}

#[test]
fn readme_has_no_text_about_the_work_on_the_repository() {
    // Given the README, when it is searched, then no factory or publish-state text is found.
    let forbidden = [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ];
    for text in forbidden {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_other_languages_come_after_the_example() {
    // Given the README, when it has ## Other languages, then that section follows ## Example.
    if README.lines().any(|line| line == "## Other languages") {
        assert!(heading_position("## Example") < heading_position("## Other languages"));
    }
}

#[test]
fn readme_lists_each_language_with_status_and_document() {
    // Given the README, when ## Other languages is read, then each language has a header,
    // a status and a link to its document, in the stated order.
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let section = README
        .split("\n## Other languages\n")
        .nth(1)
        .expect("README has no ## Other languages")
        .split("\n## ")
        .next()
        .unwrap();
    let mut last = 0;
    for (header, document) in languages {
        let start = section
            .find(&format!("\n{header}\n"))
            .unwrap_or_else(|| panic!("no header {header}"));
        assert!(start >= last, "{header} is out of order");
        last = start;
        let body = section[start + header.len() + 2..]
            .split("\n### ")
            .next()
            .unwrap();
        let status_ok = body.contains("Status: complete, not yet published.")
            || body.contains("Status: partial.");
        assert!(status_ok, "{header} has no valid status");
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link to {document}"
        );
    }
}
