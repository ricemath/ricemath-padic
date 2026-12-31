//! Release workflows must run to their end: each program is installed, each `LIB_` name is defined.
use std::path::PathBuf;

fn jobs(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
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
            out.push((t.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some(j) = out.last_mut() {
            j.1.push(line.to_string());
        }
    }
    out
}

fn calls(line: &str, prog: &str) -> bool {
    let t = line
        .trim_start()
        .trim_start_matches("- ")
        .trim_start_matches("run:")
        .trim_start();
    if t.starts_with('#') {
        return false;
    }
    let mut prev_ok = true;
    let words: Vec<&str> = t.split_whitespace().collect();
    for w in &words {
        if prev_ok && *w == prog {
            return true;
        }
        prev_ok = matches!(
            *w,
            "&&" | "||" | ";" | "|" | "then" | "do" | "sudo" | "run:" | "$("
        ) || w.ends_with(';')
            || w.starts_with('(')
            || w.starts_with("$(");
        if w.starts_with('(') && &w[1..] == prog {
            return true;
        }
    }
    false
}

fn check(name: &str, text: &str) -> Vec<String> {
    let mut errs = Vec::new();
    // Each used LIB_ name is defined.
    let mut used: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut rest = line;
        while let Some(i) = rest.find("LIB_") {
            let tail = &rest[i..];
            let n: String = tail
                .chars()
                .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
                .collect();
            let before_colon = rest[..i].trim().is_empty() && tail[n.len()..].starts_with(':');
            if !before_colon && !used.contains(&n) {
                used.push(n.clone());
            }
            rest = &tail[n.len()..];
        }
    }
    for n in used {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{n}:")));
        if !defined {
            errs.push(format!("{name}: {n} is used and not defined"));
        }
    }
    for (job, lines) in jobs(text) {
        let body = lines.join("\n");
        for (i, l) in lines.iter().enumerate() {
            let before = lines[..i].join("\n");
            if calls(l, "cpanm") {
                let ok = before.contains("cpanminus")
                    && before.contains("PERL5LIB=")
                    && before.contains("GITHUB_ENV");
                if !ok {
                    errs.push(format!(
                        "{name}: job {job} calls cpanm with no earlier install and PERL5LIB"
                    ));
                }
            }
            if (calls(l, "pytest") || l.contains("-m pytest"))
                && !before
                    .lines()
                    .any(|b| b.contains("pip install") && b.contains("pytest"))
            {
                errs.push(format!(
                    "{name}: job {job} calls pytest with no earlier install"
                ));
            }
            for p in ["javac", "java", "mvn"] {
                if calls(l, p) && !before.contains("actions/setup-java@") {
                    errs.push(format!(
                        "{name}: job {job} calls {p} with no earlier setup-java"
                    ));
                }
            }
        }
        if body.contains("JAVA_HOME_") {
            errs.push(format!("{name}: job {job} looks for a named Java"));
        }
    }
    errs
}

#[test]
fn workflows_run_to_their_end() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows here (unpacked crate); check skipped");
        return;
    }
    let mut errs = Vec::new();
    let mut count = 0;
    for e in std::fs::read_dir(&dir).expect("read workflows") {
        let p = e.expect("entry").path();
        if p.extension().and_then(|s| s.to_str()) != Some("yml") {
            continue;
        }
        let text = std::fs::read_to_string(&p).expect("read workflow");
        count += 1;
        errs.extend(check(&p.file_name().unwrap().to_string_lossy(), &text));
    }
    assert!(count > 0, "no workflow file found in {}", dir.display());
    assert!(errs.is_empty(), "workflow faults:\n{}", errs.join("\n"));
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let bad = "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let errs = check("bad.yml", bad);
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].contains("LIB_B"));
}

#[test]
fn missing_installs_are_found() {
    let bad = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest -q\n      - run: mvn -B package\n";
    assert_eq!(check("bad.yml", bad).len(), 3);
    let good = "jobs:\n  t:\n    steps:\n      - run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n      - run: cpanm X\n";
    assert_eq!(check("good.yml", good).len(), 0);
}
