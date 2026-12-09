"""Check the npm release workflow (standard library only, no network).

Publish steps need a tag-only job with `environment: npm`; a manual run needs a dry run;
the tag must be `npm-v*`, checked against wasm/js/package.json; actions pinned by sha.
Run: python3 -I tools/check_npm_workflow.py [--self-test] [PATH]
"""

from __future__ import annotations

import pathlib
import re
import sys

DEFAULT_PATH = ".github/workflows/npm.yml"
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAGS = re.compile(r"^    tags:\s*\[(.*)\]\s*$")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*['\"]?([^'\"\s#]+)")
FULL_SHA = re.compile(r"@[0-9a-f]{40}$")
PUBLISH = re.compile(r"\bnpm publish\b(?!.*--dry-run)")
TAG_IF = "github.ref_type == 'tag'"


def _jobs(lines: list[str]) -> list[tuple[str, int, list[str]]]:
    """Split the workflow into (job name, header line number, body lines)."""
    jobs: list[tuple[str, int, list[str]]] = []
    for number, line in enumerate(lines, 1):
        head = JOB.match(line)
        if head:
            jobs.append((head.group(1), number, []))
        elif jobs:
            jobs[-1][2].append(line)
    return jobs


def _line_rules(path: str, lines: list[str]) -> list[str]:
    """Tag pattern and action pin rules, one line at a time."""
    found: list[str] = []
    for number, line in enumerate(lines, 1):
        tags = TAGS.match(line)
        if tags and tags.group(1).strip() != "'npm-v*'":
            found.append(f"{path}:{number}: tag pattern must be npm-v*, not {tags.group(1)}")
        uses = USES.match(line)
        if uses and not FULL_SHA.search(uses.group(1)) and not uses.group(1).startswith("./"):
            found.append(f"{path}:{number}: action {uses.group(1)} is not pinned by a full sha")
    return found


def _publish_rules(path: str, jobs: list[tuple[str, int, list[str]]]) -> list[str]:
    """Each npm publish line needs a tag-only job, environment npm and no dry-run skip."""
    found: list[str] = []
    for name, number, body in jobs:
        if_text = next((line for line in body if line.startswith("    if:")), "")
        has_env = "    environment: npm" in body
        for offset, line in enumerate(body, number + 1):
            if not PUBLISH.search(line) or line.lstrip().startswith("#"):
                continue
            if TAG_IF not in if_text or "workflow_dispatch" in if_text:
                found.append(
                    f"{path}:{offset}: npm publish without --dry-run can run on "
                    f"workflow_dispatch (job {name} needs if: {TAG_IF})"
                )
            if not has_env:
                found.append(f"{path}:{offset}: npm publish has no environment: npm (job {name})")
    return found


def _global_rules(path: str, lines: list[str], text: str) -> list[str]:
    """Rules that need the whole file: tags line, dry run step, tag/version check."""
    found: list[str] = []
    if not any(TAGS.match(line) for line in lines):
        found.append(f"{path}: no push tags line: the tag pattern must be npm-v*")
    if "npm publish --dry-run" not in text:
        found.append(f"{path}: no npm publish --dry-run step for a manual run")
    if "npm-v$version" not in text or "wasm/js/package.json" not in text:
        found.append(
            f"{path}: the tag/version check is missing: "
            "a tag must equal npm-v$version from wasm/js/package.json"
        )
    return found


def problems_in(path: str, text: str) -> list[str]:
    """Return one message per broken rule, each naming the file and line."""
    lines = text.splitlines()
    return (
        _line_rules(path, lines)
        + _publish_rules(path, _jobs(lines))
        + _global_rules(path, lines, text)
    )


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag check
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$TAG" = "npm-v$version"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

CASES = {
    "dispatch publish": (
        "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
        "",
        "can run on workflow_dispatch",
    ),
    "publish without environment": ("    environment: npm\n", "", "no environment: npm"),
    "tag pattern": ("tags: ['npm-v*']", "tags: ['v*']", "tag pattern must be npm-v*"),
    "tag check missing": ("npm-v$version", "v$version", "tag/version check is missing"),
    "unpinned action": (
        "checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "checkout@v4", "not pinned"),
    "no dry run": (
        "npm publish --dry-run --access public", "echo skipped", "no npm publish --dry-run"),
}


def self_test() -> int:
    """Check the good file is clean and each case fails with its rule."""
    path = "self-test.yml"
    if problems_in(path, GOOD):
        print(f"self-test: good file reported {problems_in(path, GOOD)}", file=sys.stderr)
        return 1
    for name, (old, new, rule) in CASES.items():
        if old not in GOOD:
            print(f"self-test: case {name} does not apply to the good file", file=sys.stderr)
            return 1
        found = problems_in(path, GOOD.replace(old, new))
        if not any(rule in message for message in found):
            print(f"self-test: case {name} did not fail with '{rule}': {found}", file=sys.stderr)
            return 1
    print("self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check one workflow file."""
    if argv[:1] == ["--self-test"]:
        return self_test()
    target = argv[0] if argv else DEFAULT_PATH
    found = problems_in(target, pathlib.Path(target).read_text(encoding="utf-8"))
    for message in found:
        print(f"check_npm_workflow: ERROR: {message}", file=sys.stderr)
    if found:
        return 1
    print(f"check_npm_workflow: {target} ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
