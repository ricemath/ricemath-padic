"""Check the action pins of every workflow file (standard library only, no network).

Every `uses: owner/repo@<ref>` line must pin a full 40-character lowercase commit hash, and no
workflow may pin a commit that does not exist upstream (the known bad pins are listed below).
Run from the repository root: python3 -I tools/check_action_pins.py [--self-test]
"""

from __future__ import annotations

import pathlib
import re
import sys
import tempfile

# Pins that do not exist upstream, with the correct replacement.
BAD_PINS = {
    "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b": (
        "this commit does not exist upstream; use "
        "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
    ),
}
USES = re.compile(r"""^\s*(?:-\s*)?uses:\s*['"]?([^'"\s#]+)""")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
WORKFLOW_GLOBS = (".github/workflows/*.yml", ".github/workflows/*.yaml")


def problems_in(path: str, text: str) -> list[str]:
    """Return one message per bad line of one workflow file."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        for pin, reason in BAD_PINS.items():
            if pin in line:
                found.append(f"{path}:{number}: pins {pin}: {reason}")
        match = USES.match(line)
        if match is None:
            continue
        target = match.group(1)
        if target.startswith(("./", "docker://")) or "@" not in target:
            continue
        ref = target.rsplit("@", 1)[1]
        if not FULL_SHA.match(ref):
            found.append(f"{path}:{number}: uses {target}: ref is not a full lowercase hash")
    return found


def check_tree(root: pathlib.Path) -> list[str]:
    """Return the problems of every workflow file under root."""
    found: list[str] = []
    for pattern in WORKFLOW_GLOBS:
        for path in sorted(root.glob(pattern)):
            text = path.read_text(encoding="utf-8")
            found.extend(problems_in(path.relative_to(root).as_posix(), text))
    return found


def self_test() -> None:
    """Check the bad pin, a short sha and a correct file, then a tree of the three."""
    bad_pin = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish"
        "@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3\n"
    )
    short_sha = "jobs:\n  a:\n    steps:\n      - uses: actions/checkout@3d3c42e # v7\n"
    correct = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    cases = (
        ("bad-pin.yml", bad_pin, True),
        ("short-sha.yml", short_sha, True),
        ("correct.yml", correct, False),
    )
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        workflows = root / ".github" / "workflows"
        workflows.mkdir(parents=True)
        for name, text, _ in cases:
            (workflows / name).write_text(text, encoding="utf-8")
        for name, _, should_fail in cases:
            name_path = f".github/workflows/{name}"
            text = (workflows / name).read_text(encoding="utf-8")
            found = problems_in(name_path, text)
            if bool(found) != should_fail:
                msg = f"gate: ERROR: self-test {name}: expected failure={should_fail}, got {found}"
                raise SystemExit(msg)
            if should_fail and not found[0].startswith(f"{name_path}:"):
                msg = f"gate: ERROR: self-test {name}: the message does not name the file and line"
                raise SystemExit(msg)
        tree = check_tree(root)
        if len(tree) != 2:
            msg = f"gate: ERROR: self-test tree: expected 2 problems, got {tree}"
            raise SystemExit(msg)
    print("check_action_pins: self-test passed")


def main(argv: list[str]) -> None:
    """Run the self-test when asked, then check the repository's workflows."""
    if "--self-test" in argv:
        self_test()
    found = check_tree(pathlib.Path())
    if found:
        msg = "gate: ERROR: " + "\ngate: ERROR: ".join(found)
        raise SystemExit(msg)
    print("check_action_pins: every workflow pin is a full commit hash; no known bad pin")


if __name__ == "__main__":
    main(sys.argv[1:])
