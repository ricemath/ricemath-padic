//! Every workflow job that runs cargo offline (or csharp/pack.sh) must run `cargo fetch` in an earlier step.
use std::path::PathBuf;

/// Returns the names of jobs whose steps run an offline cargo call (or pack.sh) before any `cargo fetch`.
fn offline_jobs_without_fetch(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let mut in_jobs = false;
    let mut job = String::new();
    let mut needs_fetch = false; // an offline call was seen and no fetch yet
    let mut fetched = false;
    let mut flagged = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let t = line.trim_end();
        let is_job = t.len() > 3
            && t.starts_with("  ")
            && !t.starts_with("   ")
            && t.ends_with(':')
            && !t.trim_start().starts_with('#');
        if is_job {
            job = t.trim().trim_end_matches(':').to_string();
            needs_fetch = false;
            fetched = false;
            flagged = false;
            continue;
        }
        let s = t.trim_start();
        if s.contains("cargo fetch") {
            fetched = true;
        }
        let offline =
            (s.contains("cargo") && s.contains("--offline")) || s.contains("csharp/pack.sh");
        if offline && !fetched {
            needs_fetch = true;
        }
        if needs_fetch && !fetched && !flagged {
            bad.push(job.clone());
            flagged = true;
        }
    }
    bad
}

fn workflow_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() { Some(dir) } else { None }
}

#[test]
fn offline_job_without_fetch_fails() {
    let bad = "jobs:\n  pack:\n    steps:\n      - run: cargo build --offline --locked\n";
    assert_eq!(offline_jobs_without_fetch(bad), vec!["pack".to_string()]);
    let good = "jobs:\n  pack:\n    steps:\n      - run: cargo fetch --locked\n      - run: cargo build --offline\n";
    assert_eq!(offline_jobs_without_fetch(good), Vec::<String>::new());
}

#[test]
fn nuget_pack_job_fetches_before_pack() {
    let Some(dir) = workflow_dir() else {
        println!("no .github/workflows here (unpacked crate); check skipped");
        return;
    };
    let text = std::fs::read_to_string(dir.join("nuget.yml")).expect("read nuget.yml");
    let pack = text.find("csharp/pack.sh").expect("pack step");
    let fetch = text.find("cargo fetch --locked").expect("fetch step");
    assert!(fetch < pack, "cargo fetch must come before csharp/pack.sh");
}

#[test]
fn all_workflows_fetch_before_offline_calls() {
    let Some(dir) = workflow_dir() else {
        println!("no .github/workflows here (unpacked crate); check skipped");
        return;
    };
    let mut failures = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("read workflows") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read workflow");
        for job in offline_jobs_without_fetch(&text) {
            failures.push(format!("{}: {}", path.display(), job));
        }
    }
    assert!(
        failures.is_empty(),
        "jobs with offline cargo and no earlier fetch: {failures:?}"
    );
}
