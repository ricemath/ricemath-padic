//! Checks on Linux that the shared library has its SONAME and that a program linked with its full path needs only the short name.
#[cfg(target_os = "linux")]
mod linux {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const SHORT: &str = "libricemath_padic_capi.so";

    fn library() -> Result<PathBuf, String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let path = root.join("target/release").join(SHORT);
        if path.exists() {
            Ok(path)
        } else {
            Err(format!(
                "build first: cargo build --offline --release -p ricemath-padic-capi ({})",
                path.display()
            ))
        }
    }

    fn readelf(args: &[&str], file: &Path) -> Result<String, String> {
        let out = Command::new("readelf")
            .args(args)
            .arg(file)
            .output()
            .map_err(|e| format!("readelf could not start: {e}"))?;
        if !out.status.success() {
            return Err("readelf failed".to_string());
        }
        String::from_utf8(out.stdout).map_err(|e| format!("readelf output is not UTF-8: {e}"))
    }

    #[test]
    fn soname_is_the_short_name() -> Result<(), String> {
        // Given a Linux build, when the SONAME is read, then it is libricemath_padic_capi.so.
        let lib = library()?;
        let dynamic = readelf(&["-d"], &lib)?;
        if dynamic.contains(&format!("Library soname: [{SHORT}]")) {
            Ok(())
        } else {
            Err(dynamic)
        }
    }

    #[test]
    fn program_linked_with_full_path_needs_only_short_name() -> Result<(), String> {
        // Given a program linked with the full path of the library, when its NEEDED list is read, then it has the short name only.
        let lib = library()?;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-linux");
        std::fs::create_dir_all(&out_dir).map_err(|e| format!("cannot create folder: {e}"))?;
        let exe = out_dir.join("smoke-full-path");
        let status = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(root.join("capi/tests/smoke.c"))
            .arg(&lib)
            .args(["-lm", "-ldl", "-lpthread", "-o"])
            .arg(&exe)
            .status()
            .map_err(|e| format!("cc could not start: {e}"))?;
        if !status.success() {
            return Err("cc failed".to_string());
        }
        let dynamic = readelf(&["-d"], &exe)?;
        let needed: Vec<&str> = dynamic
            .lines()
            .filter(|line| line.contains("(NEEDED)"))
            .collect();
        if !needed
            .iter()
            .any(|line| line.contains(&format!("[{SHORT}]")))
        {
            return Err(dynamic);
        }
        if needed.iter().any(|line| line.contains('/')) {
            return Err(format!("a folder is in NEEDED: {needed:?}"));
        }
        Ok(())
    }
}
