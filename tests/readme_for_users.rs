//! README.md is the crate page on crates.io: it is for users of the crate only.

const README: &str = include_str!("../README.md");
const LIB: &str = include_str!("../src/lib.rs");

fn heading_position(heading: &str) -> usize {
    README
        .lines()
        .position(|line| line == heading)
        .unwrap_or_else(|| panic!("README has no heading {heading}"))
}

/// The public functions that the crate root re-exports (lower-case names after `pub use`).
fn crate_functions() -> Vec<String> {
    let mut names = Vec::new();
    for part in LIB.split("pub use ").skip(1) {
        let item = part.split(';').next().unwrap();
        let list = item.split_once("::").map_or(item, |(_, rest)| rest);
        for word in list.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if !word.is_empty() && word == word.to_lowercase() {
                names.push(word.to_string());
            }
        }
    }
    names
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name only.
    assert_eq!(README.lines().next(), Some("# ricemath-padic"));
}

#[test]
fn readme_languages_line_and_description_come_before_install() {
    // Given the README, when its start is read, then the Languages line and the plain
    // description come before Install.
    let install = heading_position("## Install");
    let languages = README
        .lines()
        .position(|line| line.starts_with("**Languages:** [Rust]("))
        .expect("no Languages line");
    let plain = README
        .lines()
        .position(|line| line.starts_with("`ricemath-padic` is a library for a kind of number"))
        .expect("no plain description");
    assert!(languages < plain && plain < install);
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when the headings are read, then they follow the stated order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = heading_position(heading);
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-padic"));
}

#[test]
fn readme_has_no_other_languages_section_and_no_unpublished_status() {
    // Given the README, when it is searched, then the old section and status are gone.
    assert!(!README.contains("## Other languages"));
    assert!(!README.contains("not yet published"));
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
fn readme_has_release_notes_with_dates_and_the_footer() {
    // Given the README, when it is searched, then it has dated release notes and the footer.
    let notes = README
        .split("\n## Release notes\n")
        .nth(1)
        .expect("no release notes");
    assert!(notes.contains("0.1.1 (2026-12-08)") && notes.contains("0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1 (").unwrap() < notes.find("0.1.0 (").unwrap());
    assert!(notes.contains("0.1.2 (2026-12-14)"));
    assert!(notes.find("0.1.2 (").unwrap() < notes.find("0.1.1 (").unwrap());
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("MIT licence") && README.contains("Apache Licence 2.0"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_has_a_section_for_each_public_function() {
    // Given the public functions of the crate, when the README is read, then each function
    // has a section with plain words, call, inputs, result, errors, example and method,
    // and the index links to it.
    let names = crate_functions();
    assert!(names.len() >= 40, "too few functions: {}", names.len());
    for name in names {
        let head = format!("\n### `{name}`\n");
        let section = README
            .split(&head)
            .nth(1)
            .unwrap_or_else(|| panic!("no section for {name}"))
            .split("\n### ")
            .next()
            .unwrap()
            .split("\n## ")
            .next()
            .unwrap();
        for key in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(key), "{name} has no {key}");
        }
        let link = format!("| [`{name}`](#{name}) |");
        assert!(README.contains(&link), "no index link for {name}");
    }
}

#[test]
fn readme_links_are_absolute_or_in_page() {
    // Given the README, when its links are read, then each is an https link or a # link.
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link {target:?}"
        );
    }
}
