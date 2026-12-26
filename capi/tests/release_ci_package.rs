//! Checks that release-ci.yml tests the unpacked crate package in each of its three jobs.
#[cfg(test)]
mod workflow {
    fn jobs() -> Vec<(String, String)> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.github/workflows/release-ci.yml");
        let text = std::fs::read_to_string(path).unwrap();
        let (_, body) = text.split_once("\njobs:\n").unwrap();
        let mut out: Vec<(String, String)> = Vec::new();
        for line in body.lines() {
            if let Some(name) = line.strip_prefix("  ").and_then(|l| l.strip_suffix(':')) {
                if !name.starts_with(' ') && !name.is_empty() {
                    out.push((name.to_string(), String::new()));
                    continue;
                }
            }
            if let Some(last) = out.last_mut() {
                last.1.push_str(line);
                last.1.push('\n');
            }
        }
        out
    }

    fn job(name: &str) -> String {
        jobs().into_iter().find(|(n, _)| n == name).unwrap().1
    }

    const ONE_CRATE: &str = "expected exactly one .crate file";

    #[test]
    fn each_job_tests_the_unpacked_package() {
        for name in ["native", "musl", "emulated"] {
            let text = job(name);
            assert!(
                text.contains("cargo package --no-verify --allow-dirty --locked"),
                "{name}"
            );
            assert!(text.contains("tar -xzf"), "{name}");
            assert!(text.contains("-*.crate"), "{name}");
        }
        assert!(job("native").contains(
            "CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/package-test\" cargo test --release"
        ));
        assert!(job("emulated").contains("cross test --release --target ${{ matrix.target }}"));
        assert!(job("emulated").contains("CROSS_CONFIG"));
    }

    #[test]
    fn native_and_alpine_check_for_exactly_one_crate_file() {
        assert!(job("native").contains(ONE_CRATE));
        assert!(job("musl").contains(ONE_CRATE));
    }

    #[test]
    fn windows_path_goes_through_cygpath() {
        assert!(job("native").contains("cygpath -u"));
    }

    #[test]
    fn emulated_cross_config_names_each_target() {
        let config = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml"),
        )
        .unwrap();
        let emulated = job("emulated");
        for target in emulated
            .lines()
            .filter_map(|l| l.trim().strip_prefix("- "))
            .filter(|t| t.contains("-unknown-linux-"))
        {
            assert!(config.contains(&format!("[target.{target}]")), "{target}");
        }
    }
}
