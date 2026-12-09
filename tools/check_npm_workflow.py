"""Check the npm release workflow (standard library only, no network).

Rules, each with the file and line it names:
  1. A step that runs `npm publish` without `--dry-run` must sit in a job that has
     `environment: npm` and whose `if:` requires a tag (`github.ref_type == 'tag'`)
     and does not allow `workflow_dispatch`.
  2. The workflow must run `npm publish --dry-run` for a manual run.
  3. The tag pattern of `push` must be `npm-v*`.
  4. A tag must be checked against `npm-v` plus the version of wasm/js/package.json.
  5. Every `uses:` line must pin an action by a 40-character commit sha.

Run from the repository root:
  python3 -I tools/check_npm_workflow.py [--self-test] [PATH]
PATH defaults to .github/workflows/npm.yml.
"""

from __future__ import annotations

import pathlib
import re
import sys

DEFAULT_PATH = ".github/workflows/npm.yml"
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
IF_LINE = re.compile(r"^    if:\s*(.*)$")
ENV_NPM = re.compile(r"^    environment:\s*npm\s*$")
TAG_PUSH = re.compile(r"^    tags:\s*\[(.*)\]\s*$")
USES = re.compile(r"""^\s*(?:-\s*)?uses:\s*['"]?([^'"\s#]+)""")
FULL_SHA = re.compile(r"@[0-9a-f]{40}$")
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = re.compile(r"\bnpm publish\b.*--dry-run")
TAG_CHECK = "npm-v$version"
PACKAGE_JSON = "wasm/js/package.json"


def scan_jobs(lines: list[str]) -> tuple[dict[int, str], dict[str, str], dict[str, bool]]:
    """Map each line number to its job, and record each job's if: and environment."""
    job_of: dict[int, str] = {}
    job_if: dict[str, str] = {}
    job_env: dict[str, bool] = {}
    current = ""
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if line == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = JOB.match(line)
        if match:
            current = match.group(1)
            job_if[current] = ""
            job_env[current] = False
            continue
        job_of[number] = current
        if_match = IF_LINE.match(line)
        if if_match and current:
            job_if[current] = if_match.group(1)
        if ENV_NPM.match(line) and current:
            job_env[current] = True
    return job_of, job_if, job_env


def check_tags_and_uses(path: str, lines: list[str]) -> list[str]:
    """Check the push tag pattern and that every action is pinned by a full sha."""
    found: list[str] = []
    tag_pattern_seen = False
    for number, line in enumerate(lines, 1):
        tags = TAG_PUSH.match(line)
        if tags:
            tag_pattern_seen = True
            if tags.group(1).strip() != "'npm-v*'":
                found.append(
                    f"{path}:{number}: tag pattern must be npm-v*, not {tags.group(1)}"
                )
        uses = USES.match(line)
        if uses:
            target = uses.group(1)
            if not FULL_SHA.search(target) and not target.startswith("./"):
                found.append(
                    f"{path}:{number}: action {target} is not pinned by a 40-character sha"
                )
    if not tag_pattern_seen:
        found.append(f"{path}: no push tags line: the tag pattern must be npm-v*")
    return found


def check_publish(path: str, lines: list[str]) -> list[str]:
    """Check every npm publish without --dry-run: tag-only job and environment npm."""
    found: list[str] = []
    job_of, job_if, job_env = scan_jobs(lines)
    for number, line in enumerate(lines, 1):
        if not PUBLISH.search(line) or line.lstrip().startswith("#"):
            continue
        if DRY_RUN.search(line):
            continue
        job = job_of.get(number, "")
        condition = job_if.get(job, "")
        if "github.ref_type == 'tag'" not in condition or "workflow_dispatch" in condition:
            found.append(
                f"{path}:{number}: npm publish without --dry-run can run on "
                f"workflow_dispatch (job {job} needs if: github.ref_type == 'tag')"
            )
        if not job_env.get(job, False):
            found.append(f"{path}:{number}: npm publish has no environment: npm (job {job})")
    return found


def problems_in(path: str, text: str) -> list[str]:
    """Return one message per broken rule, each naming the file and line."""
    lines = text.splitlines()
    found = check_tags_and_uses(path, lines)
    found += check_publish(path, lines)
    if not any(DRY_RUN.search(line) for line in lines if not line.lstrip().startswith("#")):
        found.append(f"{path}: no npm publish --dry-run step for a manual run")
    if TAG_CHECK not in text or PACKAGE_JSON not in text:
        found.append(
            f"{path}: the tag/version check is missing: a tag must equal "
            f"{TAG_CHECK} from {PACKAGE_JSON}"
        )
    return found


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


def self_test() -> int:
    """Check the good text passes and each broken variant fails with its rule."""
    path = "self-test.yml"
    good_found = problems_in(path, GOOD)
    if good_found:
        print(f"self-test: good file reported {good_found}", file=sys.stderr)
        return 1
    cases = {
        "dispatch publish": (
            "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
            "",
            "can run on workflow_dispatch",
        ),
        "publish without environment": (
            "    environment: npm\n", "", "no environment: npm",
        ),
        "tag pattern": ("tags: ['npm-v*']", "tags: ['v*']", "tag pattern must be npm-v*"),
        "tag check missing": ("npm-v$version", "v$version", "tag/version check is missing"),
        "unpinned action": (
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
            "actions/checkout@v4",
            "not pinned",
        ),
        "no dry run": (
            "npm publish --dry-run --access public", "echo skipped",
            "no npm publish --dry-run",
        ),
    }
    for name, (old, new, rule) in cases.items():
        if old not in GOOD:
            print(f"self-test: case {name} does not apply to the good file", file=sys.stderr)
            return 1
        found = problems_in(path, GOOD.replace(old, new))
        if not any(rule in message for message in found):
            print(
                f"self-test: case {name} did not fail with '{rule}': {found}",
                file=sys.stderr,
            )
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
