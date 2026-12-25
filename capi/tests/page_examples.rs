//! Runs each example block of docs/c-api.md and compares its output with the text block after it.
#[cfg(all(test, unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(test)]
mod page {
    #[cfg(all(unix, not(target_env = "musl")))]
    use core::fmt::Write as _;
    use std::path::{Path, PathBuf};
    #[cfg(all(unix, not(target_env = "musl")))]
    use std::process::Command;

    #[cfg(all(unix, not(target_env = "musl")))]
    use super::tool_present::tool_present;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    /// Return (name, code, expected output) of each example block of the page.
    fn examples(page: &str) -> Vec<(String, String, String)> {
        let mut out = Vec::new();
        let mut rest = page;
        while let Some(i) = rest.find("<!-- example: ") {
            rest = &rest[i + "<!-- example: ".len()..];
            let name = rest.split(" -->").next().unwrap().to_string();
            let code = rest
                .split("```c\n")
                .nth(1)
                .unwrap()
                .split("```")
                .next()
                .unwrap();
            let after = rest
                .split("```text\n")
                .nth(1)
                .unwrap()
                .split("```")
                .next()
                .unwrap();
            out.push((name, code.to_string(), after.to_string()));
        }
        out
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    fn library() -> PathBuf {
        let lib = root().join("target/release/libricemath_padic_capi.a");
        if !lib.exists() {
            let status = Command::new("cargo")
                .args([
                    "build",
                    "--offline",
                    "--release",
                    "-p",
                    "ricemath-padic-capi",
                ])
                .current_dir(root())
                .status()
                .unwrap();
            assert!(status.success());
        }
        lib
    }

    #[cfg(all(unix, not(target_env = "musl")))]
    #[test]
    fn page_examples_print_what_the_page_shows() {
        // Given docs/c-api.md, when each example block is compiled and run against the static
        // library, then its output equals the text block after it.
        let page = std::fs::read_to_string(root().join("docs/c-api.md")).unwrap();
        let prelude = page
            .split("<!-- prelude of the examples -->\n```c\n")
            .nth(1)
            .expect("no prelude block")
            .split("```")
            .next()
            .unwrap();
        let list = examples(&page);
        assert!(list.len() >= 50, "the page has {} examples", list.len());
        let mut program = String::from(prelude);
        program.push_str("int main(void) {\n");
        for (name, code, _) in &list {
            writeln!(
                program,
                "    (void)printf(\"\\001{name}\\002\");\n    {{\n{code}    }}\n"
            )
            .unwrap();
        }
        program.push_str("    return 0;\n}\n");
        let dir = root().join("target/page_examples");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("page.c"), program).unwrap();
        let lib = library();
        if !tool_present("cc", "--version") {
            return;
        }
        let compile = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(dir.join("page.c"))
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(dir.join("page"))
            .output()
            .unwrap();
        assert!(
            compile.status.success(),
            "{}",
            String::from_utf8_lossy(&compile.stderr)
        );
        let run = Command::new(dir.join("page")).output().unwrap();
        assert!(run.status.success());
        let actual = String::from_utf8(run.stdout).unwrap();
        std::fs::write(dir.join("actual.txt"), &actual).unwrap();
        let parts: Vec<&str> = actual.split('\x01').skip(1).collect();
        assert_eq!(parts.len(), list.len());
        for (part, (name, _, expected)) in parts.iter().zip(&list) {
            let (got_name, got) = part.split_once('\x02').unwrap();
            assert_eq!(got_name, name);
            assert_eq!(got, expected, "example {name}");
        }
    }

    #[test]
    fn page_has_a_section_for_each_function() {
        // Given the header, when its functions are listed, then docs/c-api.md has a section and an
        // example for each of them.
        let header = std::fs::read_to_string(root().join("capi/include/ricemath_padic.h")).unwrap();
        let page = std::fs::read_to_string(root().join("docs/c-api.md")).unwrap();
        let mut count = 0;
        for line in header
            .lines()
            .filter(|l| l.contains("rm_padic_") && l.ends_with(");"))
        {
            let name = line
                .split("rm_padic_")
                .nth(1)
                .unwrap()
                .split('(')
                .next()
                .unwrap();
            if name.starts_with("int128") {
                continue;
            }
            count += 1;
            assert!(
                page.contains(&format!("\n### `{name}`\n")),
                "no section for {name}"
            );
            assert!(
                page.contains(&format!("<!-- example: {name} -->")),
                "no example for {name}"
            );
            assert!(
                page.contains(line) || page.contains(&format!("rm_padic_{name}(")),
                "no call for {name}"
            );
        }
        assert!(count >= 51, "only {count} functions");
    }
}
