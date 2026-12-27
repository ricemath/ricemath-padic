//! Checks on Linux that the shared library has its SONAME and that a program linked with its full path needs only the short name.
#[cfg(target_os = "linux")]
mod linux {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const SHORT: &str = "libricemath_padic_capi.so";

    fn library() -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let path = root.join("target/release").join(SHORT);
        assert!(
            path.exists(),
            "build first: cargo build --offline --release -p ricemath-padic-capi ({})",
            path.display()
        );
        path
    }

    fn readelf(args: &[&str], file: &Path) -> String {
        let out = Command::new("readelf")
            .args(args)
            .arg(file)
            .output()
            .unwrap();
        assert!(out.status.success(), "readelf failed");
        String::from_utf8(out.stdout).unwrap()
    }

    #[test]
    fn soname_is_the_short_name() {
        // Given a Linux build, when the SONAME is read, then it is libricemath_padic_capi.so.
        let lib = library();
        let dynamic = readelf(&["-d"], &lib);
        assert!(
            dynamic.contains(&format!("Library soname: [{SHORT}]")),
            "{dynamic}"
        );
    }

    #[test]
    fn program_linked_with_full_path_needs_only_short_name() {
        // Given a program linked with the full path of the library, when its NEEDED list is read, then it has the short name only.
        let lib = library();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-linux");
        std::fs::create_dir_all(&out_dir).unwrap();
        let exe = out_dir.join("smoke-full-path");
        let status = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(root.join("capi/tests/smoke.c"))
            .arg(&lib)
            .args(["-lm", "-ldl", "-lpthread", "-o"])
            .arg(&exe)
            .status()
            .unwrap();
        assert!(status.success(), "cc failed");
        let dynamic = readelf(&["-d"], &exe);
        let needed: Vec<&str> = dynamic
            .lines()
            .filter(|line| line.contains("(NEEDED)"))
            .collect();
        assert!(
            needed
                .iter()
                .any(|line| line.contains(&format!("[{SHORT}]"))),
            "{dynamic}"
        );
        assert!(
            needed.iter().all(|line| !line.contains('/')),
            "a folder is in NEEDED: {needed:?}"
        );
    }
}
