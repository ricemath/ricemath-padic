//! Says whether this processor has an x86-64 level. Usage: `cpu <baseline|x86-64-v3|x86-64-v4>`.
//! Exit 0: the level is present. Exit 1: it is not. Exit 2: bad argument.

use std::io::{self, Write};

#[cfg(target_arch = "x86_64")]
fn has(level: &str) -> Option<bool> {
    use std::arch::is_x86_feature_detected as d;
    let v3 = d!("avx")
        && d!("avx2")
        && d!("bmi1")
        && d!("bmi2")
        && d!("f16c")
        && d!("fma")
        && d!("lzcnt")
        && d!("movbe");
    match level {
        "baseline" => Some(true),
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(
            v3 && d!("avx512f") && d!("avx512bw") && d!("avx512cd") && d!("avx512dq") && d!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn has(level: &str) -> Option<bool> {
    (level == "baseline").then_some(true)
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has(&level) {
        Some(true) => println!("{level}: present"),
        Some(false) => {
            println!("{level}: absent");
            std::process::exit(1);
        }
        None => {
            let _ = writeln!(io::stderr(), "unknown level");
            std::process::exit(2);
        }
    }
}
