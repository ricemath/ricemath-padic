"""Tests of tools/bibliography.py on a small sample tree. Standard library only.

Run: python3 -I tests/bibliography/test_bibliography.py
"""

import contextlib
import importlib.util
import io
import shutil
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location(
    "bibliography", HERE.parent.parent / "tools" / "bibliography.py"
)
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = """/// Alpha.
pub fn alpha() {}

/// Beta.
pub fn beta() {}
"""
WORKS = """[book1973]
kind = "book"
authors = ["Author, A."]
title = "A Book"
year = 1973
checked = "no"
"""
FUNCS = """["alpha"]
kind = "definition"
method = "docs/methods/m.md#alpha"

["beta"]
kind = "textbook"
method = "docs/methods/m.md#beta"
refs = [ { work = "book1973", locator = "missing", read = "none", role = "see-also" } ]
"""
METHODS = "# m\n\n## alpha\n\nDefinition: alpha is defined here.\n\n## beta\n\nSource: a book.\n"


def make(**over: str) -> Path:
    """Make a sample tree that passes; `over` replaces a file text (path -> text)."""
    d = Path(tempfile.mkdtemp())
    files = {
        "src/m.rs": SRC,
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": FUNCS,
        "docs/bibliography/first-gaps.txt": "beta\n",
        "docs/missing-citations.txt": "beta\tno source text was read\n",
        "docs/methods/m.md": METHODS,
        "README.md": "# r\n",
    }
    files.update({k.replace("__", "/"): v for k, v in over.items()})
    for rel, text in files.items():
        p = d / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
    bib.main(["--write", "--root", str(d)])
    return d


def run(d: Path) -> tuple[int, str]:
    """Run --check on a tree and return the exit code and the messages."""
    err = io.StringIO()
    out = io.StringIO()
    with contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
        code = bib.main(["--check", "--root", str(d)])
    return code, err.getvalue()


class Check(unittest.TestCase):
    """Each test proves one failure of the check on a small sample."""

    def setUp(self) -> None:
        """Start with no sample trees."""
        self.dirs = []

    def tearDown(self) -> None:
        """Remove the sample trees."""
        for d in self.dirs:
            shutil.rmtree(d, ignore_errors=True)

    def tree(self, **over: str) -> Path:
        """Make a sample tree and remove it at the end of the test."""
        d = make(**over)
        self.dirs.append(d)
        return d

    def fails(self, d: Path, text: str) -> None:
        """Check that the check fails with a message that has `text`."""
        code, err = run(d)
        assert code == 1, err
        assert text in err

    def test_sample_passes(self) -> None:
        """Sample passes."""
        code, err = run(self.tree())
        assert code == 0, err

    def test_new_function_without_entry_fails_and_names_it(self) -> None:
        """New function without entry fails and names it."""
        d = self.tree()
        (d / "src/m.rs").write_text(SRC + "\n/// Gamma.\npub fn gamma() {}\n")
        self.fails(d, "gamma: no entry and not in the gap list")

    def test_incomplete_function_missing_from_gap_list_fails(self) -> None:
        """Incomplete function missing from gap list fails."""
        d = self.tree()
        (d / "docs/missing-citations.txt").write_text("")
        self.fails(d, "beta: not complete and not in docs/missing-citations.txt")

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """Gap name not in first gaps fails."""
        d = self.tree()
        (d / "docs/bibliography/first-gaps.txt").write_text("")
        self.fails(d, "beta: not in docs/bibliography/first-gaps.txt")

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Complete function in gap list fails."""
        d = self.tree()
        (d / "docs/missing-citations.txt").write_text("beta\tx\nalpha\tx\n")
        (d / "docs/bibliography/first-gaps.txt").write_text("beta\nalpha\n")
        self.fails(d, "alpha: complete but in docs/missing-citations.txt")

    def test_name_not_in_src_fails(self) -> None:
        """Name not in src fails."""
        d = self.tree()
        (d / "docs/missing-citations.txt").write_text("beta\tx\nghost\tx\n")
        (d / "docs/bibliography/first-gaps.txt").write_text("beta\nghost\n")
        self.fails(d, "ghost: no such public function in src/")

    def test_ref_to_unknown_work_fails(self) -> None:
        """Ref to unknown work fails."""
        d = self.tree()
        t = (
            (d / "docs/bibliography/functions.toml")
            .read_text()
            .replace('work = "book1973"', 'work = "nobody"')
        )
        (d / "docs/bibliography/functions.toml").write_text(t)
        self.fails(d, "ref names no work: nobody")

    def test_via_without_work_fails(self) -> None:
        """Via without work fails."""
        d = self.tree()
        t = (
            (d / "docs/bibliography/functions.toml")
            .read_text()
            .replace('locator = "missing", read = "none"', 'locator = "p. 1", read = "via"')
        )
        (d / "docs/bibliography/functions.toml").write_text(t)
        self.fails(d, "via must be the key of the work that was read")

    def test_missing_heading_fails(self) -> None:
        """Missing heading fails."""
        d = self.tree()
        (d / "docs/methods/m.md").write_text("# m\n\n## alpha\n\nDefinition: x.\n")
        self.fails(d, "beta: method heading missing")

    def test_direct_ref_without_locator_fails(self) -> None:
        """Direct ref without locator fails."""
        d = self.tree()
        t = (
            (d / "docs/bibliography/functions.toml")
            .read_text()
            .replace('read = "none"', 'read = "direct"')
        )
        (d / "docs/bibliography/functions.toml").write_text(t)
        self.fails(d, "a direct or via ref needs a locator")

    def test_direct_ref_with_locator_is_complete(self) -> None:
        """Direct ref with locator is complete."""
        d = self.tree()
        t = (
            (d / "docs/bibliography/functions.toml")
            .read_text()
            .replace('locator = "missing", read = "none"', 'locator = "p. 3", read = "direct"')
        )
        (d / "docs/bibliography/functions.toml").write_text(t)
        (d / "docs/missing-citations.txt").write_text("")
        bib.main(["--write", "--root", str(d)])
        code, err = run(d)
        assert code == 0, err

    def test_stale_written_file_fails(self) -> None:
        """Stale written file fails."""
        d = self.tree()
        with (d / "src/m.rs").open("a") as f:
            f.write("\n")
        (d / "docs/pages/bibliography.md").write_text("old\n")
        self.fails(d, "docs/pages/bibliography.md: differs from what --write gives")

    def test_spec_read_more_than_register_fails(self) -> None:
        """Spec read more than register fails."""
        d = self.tree()
        (d / "spec").mkdir()
        (d / "spec/m.yaml").write_text(
            "citations:\n  - source: A Book\n    work: book1973\n    locator: p. 1\n"
            "    read: direct\n"
        )
        self.fails(d, "read direct for book1973 is more than the register says (none)")

    def test_rustdoc_references_written_once(self) -> None:
        """Rustdoc references written once."""
        d = self.tree()
        text = (d / "src/m.rs").read_text()
        assert text.count("# References") == 2
        bib.main(["--write", "--root", str(d)])
        assert (d / "src/m.rs").read_text() == text


if __name__ == "__main__":
    unittest.main()
