//! Checks the C archive workflow and rejects unsafe release or action-pin changes.
#[cfg(test)]
mod workflow {
    const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
    const TARGETS: [&str; 5] = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ];

    fn read(relative: &str) -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(relative),
        )
        .unwrap()
    }

    fn check(workflow: &str) -> Result<(), &'static str> {
        let (header, jobs) = workflow.split_once("\njobs:\n").ok_or("no jobs")?;
        for required in [
            "  push:\n    tags: ['v*', 'c-v*']",
            "  workflow_dispatch:",
            "permissions:\n  contents: read",
        ] {
            if !header.contains(required) {
                return Err("missing trigger or read permission");
            }
        }
        let (build, release) = jobs.split_once("\n  release:\n").ok_or("no release job")?;
        let conditions: Vec<_> = release
            .lines()
            .filter(|line| line.starts_with("    if:"))
            .collect();
        if conditions != [RELEASE_GUARD] || !release.contains("    needs: build\n") {
            return Err("release must require a successful tag push build");
        }
        if build.contains("contents: write") || !release.contains("      contents: write") {
            return Err("write permission belongs to release only");
        }
        let mut actions = 0;
        for line in workflow.lines() {
            if let Some((_, action)) = line.split_once("uses:") {
                let reference = action.split_whitespace().next().ok_or("empty action")?;
                let (_, pin) = reference.rsplit_once('@').ok_or("no action pin")?;
                if pin.len() != 40 || !pin.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return Err("action pin must have 40 hex digits");
                }
                actions += 1;
            }
        }
        if actions < 4 || !build.contains("fail-fast: false") {
            return Err("missing actions or matrix isolation");
        }
        for target in TARGETS {
            if !build.contains(&format!("target: {target}\n")) {
                return Err("missing target");
            }
        }
        for required in [
            "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
            "sha256sum -c SHA256SUMS.txt",
            "gh release view",
            "gh release create",
            "gh release upload",
            "--clobber",
            "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
            "capi/Cargo.toml",
            "Cargo.toml",
            "GITHUB_REF_NAME",
        ] {
            if !release.contains(required) {
                return Err("missing checksum, version, or release operation");
            }
        }
        Ok(())
    }

    #[test]
    fn tag_archives_and_documentation_meet_the_contract() {
        // Given the workflow and page, when checked, then all release and install requirements exist.
        assert_eq!(check(&read(".github/workflows/c-release.yml")), Ok(()));
        let page = read("docs/c-api.md");
        for required in [
            "## Prebuilt archives",
            "https://github.com/ricemath/ricemath-padic/releases",
            "ricemath-padic-capi-<version>-<target>",
            "sha256sum -c SHA256SUMS.txt",
        ] {
            assert!(page.contains(required), "missing {required}");
        }
        for target in TARGETS {
            assert!(page.contains(target), "missing {target}");
        }
    }

    #[test]
    fn manual_release_and_unpinned_actions_are_rejected() {
        // Given the valid workflow, when a guard or pin is weakened, then the check rejects it.
        let workflow = read(".github/workflows/c-release.yml");
        assert_eq!(check(&workflow), Ok(()));
        for replacement in [
            "    if: github.event_name == 'workflow_dispatch'",
            "    if: startsWith(github.ref, 'refs/tags/v')",
            "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
            "",
        ] {
            assert!(check(&workflow.replace(RELEASE_GUARD, replacement)).is_err());
        }
        for line in workflow.lines().filter(|line| line.contains("uses:")) {
            let reference = line
                .split_whitespace()
                .find(|word| word.contains('@'))
                .unwrap();
            let (action, _) = reference.rsplit_once('@').unwrap();
            assert!(check(&workflow.replace(reference, &format!("{action}@v7"))).is_err());
            assert!(check(&workflow.replace(reference, action)).is_err());
        }
    }

    #[test]
    fn ten_archives_with_levels_and_no_fma() {
        // Given the workflow, when read, then it has 10 entries, the flags and the count 10.
        let workflow = read(".github/workflows/c-release.yml");
        let (build, release) = workflow.split_once("\n  release:\n").unwrap();
        assert_eq!(build.matches("            level: ").count(), 10);
        assert_eq!(build.matches("            level: baseline\n").count(), 6);
        for level in ["x86-64-v3", "x86-64-v4"] {
            assert_eq!(build.matches(&format!("level: {level}\n")).count(), 2);
        }
        assert!(build.contains("target: aarch64-pc-windows-msvc\n            level: baseline\n            os: windows-11-arm"));
        assert!(build.contains("RUSTFLAGS=-C target-cpu=${LEVEL} -C target-feature=-fma"));
        assert!(!build.contains("target-cpu=native"));
        assert!(build.contains("-arch=$arch -host_arch=$arch"));
        assert!(build.contains("built and not run"));
        assert!(build.contains("RICEMATH_PADIC_LIB"));
        assert!(release.contains("-eq 10") && !release.contains("-eq 5"));
        assert!(release.contains("archives=(*.tar.gz *.zip)"));
        let page = read("docs/c-api.md");
        let normal = page.find("| `<target>` (normal)").unwrap();
        assert!(normal < page.find("| `x86_64-unknown-linux-gnu-x86-64-v3`").unwrap());
        assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    }
}
