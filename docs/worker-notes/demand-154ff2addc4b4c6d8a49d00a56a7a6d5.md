# PADIC-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE
Plan: write 0.1.1 in every current-version place, bump own entries in both Cargo.lock files, add a gate
check that python/pyproject.toml matches the root Cargo.toml (with a Rust test), update docs/python-release.md.
Why: the first PyPI release takes the crate version. History text of 0.1.0 stays.
- bumped versions and lock entries; next: gate check, test, release document.
