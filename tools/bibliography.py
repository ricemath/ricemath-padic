"""Check or write the source register: docs/bibliography/ and docs/methods/.

python3 -I tools/bibliography.py --check   fail when the register is wrong or a written file is old
python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                           "# References" parts, the "Sources" lines of
                                           docs/pages/functions.md and the README line
Standard library only. Use --root DIR to run on another tree (the tests do this).
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

READ_RANK = {"none": 0, "via": 1, "direct": 2}
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"
SIMPLE_KINDS = ("definition", "derived")
ALL_KINDS = ("published", "textbook", "derived", "definition", "algorithm", "constants", "same-as")
ROLES = ("formula", "algorithm", "constants", "range", "see-also")


def load_toml(path: Path) -> dict:
    """Return the tables of a TOML file."""
    with path.open("rb") as f:
        return tomllib.load(f)


def read_text(path: Path) -> str:
    """Return the text of a file, or an empty string when it is missing."""
    return path.read_text(encoding="utf-8") if path.exists() else ""


class Tree:
    """The register of one repository tree."""

    def __init__(self, root) -> None:
        """Read the register and the public functions of the tree at `root`."""
        self.root = Path(root)
        b = self.root / "docs" / "bibliography"
        self.works = load_toml(b / "works.toml")
        self.funcs = load_toml(b / "functions.toml")
        self.gaps = {}
        for line in read_text(self.root / "docs" / "missing-citations.txt").splitlines():
            if line.strip():
                name, _, why = line.partition("\t")
                self.gaps[name] = why
        self.first = {x.strip() for x in read_text(b / "first-gaps.txt").splitlines() if x.strip()}
        self.pub = self.scan_src()  # key -> (module, file, line index, indent)

    def scan_src(self) -> dict:
        """Return the public functions of src/ as key -> (module, file, line, indent)."""
        found = {}
        for path in sorted((self.root / "src").glob("*.rs")):
            lines = path.read_text(encoding="utf-8").splitlines()
            typ = None
            for i, line in enumerate(lines):
                if line.startswith("#[cfg(test)]"):
                    break
                m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)\s*\{", line)
                if m:
                    typ = m.group(1)
                elif line.startswith("}"):
                    typ = None
                m = re.match(r"(\s*)pub (?:const )?fn (\w+)", line)
                if m and (typ is not None or not m.group(1)):
                    key = (typ + "::" if typ else "") + m.group(2)
                    found[key] = (path.stem, path, i, m.group(1))
        return found

    def entry_for(self, key: str) -> tuple:
        """Return the key and the entry that covers a public function, or (None, None)."""
        if key in self.funcs:
            return key, self.funcs[key]
        if "::" in key:
            star = key.split("::")[0] + "::*"
            if star in self.funcs:
                return star, self.funcs[star]
        return None, None

    def method_text(self, entry: dict) -> str | None:
        """Return the method section of an entry, or None."""
        m = entry.get("method", "")
        if "#" not in m:
            return None
        rel, _, head = m.partition("#")
        text = read_text(self.root / rel)
        found = None
        for line in text.splitlines(keepends=True):
            if found is not None:
                if line.startswith("#"):
                    break
                found += line
            elif re.match(r"#+\s+" + re.escape(head) + r"\s*$", line):
                found = ""
        return found

    def complete(self, key, entry, seen=()):
        if entry is None:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            of = entry.get("of")
            if of in seen:
                return False
            return of in self.funcs and self.complete(of, self.funcs[of], (*seen, key))
        if kind in SIMPLE_KINDS:
            text = self.method_text(entry)
            return bool(text) and bool(re.search(r"^(Definition|Derivation):", text, re.MULTILINE))
        for r in entry.get("refs", []):
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") != "missing":
                return True
        return False


def check_register(t: Tree) -> list[str]:
    """Return the faults of the register."""
    errs = []
    for name in sorted(t.gaps):
        if name not in t.first:
            errs.append(
                f"{name}: not in docs/bibliography/first-gaps.txt; write the source, not a new gap"
            )
    known = set(t.pub) | {k for k in t.funcs if k.endswith("::*")}
    for name in sorted(set(t.funcs) | set(t.gaps)):
        if name not in known:
            errs.append(f"{name}: no such public function in src/; remove the line")
    for key, e in t.funcs.items():
        if e.get("kind") not in ALL_KINDS:
            errs.append(f"{key}: kind must be one of {', '.join(ALL_KINDS)}")
        if e.get("kind") != "same-as":
            if t.method_text(e) is None:
                errs.append(
                    f"{key}: method heading missing; write a section for {e.get('method', 'docs/methods/<module>.md#<heading>')}"
                )
        elif e.get("of") not in t.funcs:
            errs.append(f"{key}: same-as needs `of` = an entry of the plain function")
        for r in e.get("refs", []):
            w = r.get("work")
            if w not in t.works:
                errs.append(f"{key}: ref names no work: {w}; add [{w}] to works.toml")
            rd = r.get("read")
            if rd not in READ_RANK:
                errs.append(f"{key}: ref to {w}: read must be direct, via or none")
            if rd == "via" and r.get("via") not in t.works:
                errs.append(f"{key}: ref to {w}: via must be the key of the work that was read")
            if rd in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
                errs.append(
                    f"{key}: ref to {w}: a direct or via ref needs a locator; write the locator you read"
                )
            if r.get("role") not in ROLES:
                errs.append(f"{key}: ref to {w}: role must be one of {', '.join(ROLES)}")
    for key in sorted(t.pub):
        ek, e = t.entry_for(key)
        done = t.complete(ek, e)
        if e is None and key not in t.gaps:
            errs.append(
                f'{key}: no entry and not in the gap list; add ["{key}"] to docs/bibliography/functions.toml and a section to docs/methods/{t.pub[key][0]}.md'
            )
        if e is not None:
            if done and (key in t.gaps or ek in t.gaps):
                errs.append(f"{key}: complete but in docs/missing-citations.txt; remove the line")
            if not done and key not in t.gaps and ek not in t.gaps:
                errs.append(
                    f"{key}: not complete and not in docs/missing-citations.txt; write `{key}<TAB>reason`"
                )
    for k, w in t.works.items():
        if w.get("kind") not in ("paper", "book", "standard", "report", "dataset", "web", "code"):
            errs.append(f"{k}: work kind is wrong")
        for f in ("authors", "title", "year", "checked"):
            if f not in w:
                errs.append(f"{k}: work needs {f}")
    errs += check_specs(t)
    return errs


def work_read_state(t: Tree) -> dict:
    """Return the strongest read state of each work."""
    state = dict.fromkeys(t.works, "none")
    for e in t.funcs.values():
        for r in e.get("refs", []):
            w = r.get("work")
            if w in state and READ_RANK.get(r.get("read"), 0) > READ_RANK[state[w]]:
                state[w] = r["read"]
    return state


def check_specs(t: Tree) -> list[str]:
    """Return the faults of the spec citations that name a work."""
    errs = []
    state = work_read_state(t)
    for path in sorted((t.root / "spec").glob("*.yaml")) if (t.root / "spec").is_dir() else []:
        work = None
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"\s*(?:-\s*)?work:\s*(\S+)", line)
            if m:
                work = m.group(1).strip('"')
                if work not in t.works:
                    errs.append(f"{path.name}: citation names no work: {work}")
                    work = None
                continue
            m = re.match(r"\s*read:\s*(\w+)", line)
            if m and work:
                if READ_RANK.get(m.group(1), 0) > READ_RANK[state[work]]:
                    errs.append(
                        f"{path.name}: read {m.group(1)} for {work} is more than the register says ({state[work]})"
                    )
                work = None
    return errs


def author_text(w: dict) -> str:
    """Return the authors of a work as one string."""
    return "; ".join(w.get("authors", []))


def ref_line(t: Tree, r: dict) -> str:
    """Return one reference as a line of text."""
    w = t.works[r["work"]]
    s = f"{author_text(w)}, {w['title']} ({w['year']}). Role: {r['role']}. Locator: {r.get('locator', 'missing')}. Read: {r['read']}"
    if r["read"] == "via":
        s += f" (via {r['via']})"
    return s + "."


def refs_block(t: Tree, key: str, ek: str, e: dict) -> list[str]:
    """Return the lines of the rustdoc References part of one function."""
    out = []
    if e.get("kind") == "same-as":
        out.append(f"Same method as [`{e['of']}`]; see its sources.")
        return out
    out.append(f"Method: `{e['method']}`.")
    if not t.complete(ek, e):
        why = t.gaps.get(key) or t.gaps.get(ek) or "no source text was read"
        out.append(f"Open gap: {why}.")
    if e.get("refs"):
        out.append("")
    for r in e.get("refs", []):
        out.append("- " + ref_line(t, r))
    return out


def sources_line(t: Tree, ek: str, e: dict) -> str:
    """Return the Sources line of one function for the user page."""
    if e.get("kind") == "same-as":
        return f"**Sources:** same method as `{e['of']}`."
    parts = [
        f"{t.works[r['work']]['authors'][0]} {t.works[r['work']]['year']} (read: {r['read']})"
        for r in e.get("refs", [])
    ]
    s = "**Sources:** " + (
        "; ".join(parts) if parts else f"no outside work; the {e['kind']} is in the method section"
    )
    s += f". Method: `{e['method']}`."
    if not t.complete(ek, e):
        s += " Open gap: no source text was read."
    return s


def render_rustdoc(t: Tree) -> dict:
    """Path -> new text, with the References part of each public function."""
    out = {}
    by_file = {}
    for key, (_mod, path, i, ind) in t.pub.items():
        by_file.setdefault(path, []).append((i, key, ind))
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, key, ind in sorted(items, reverse=True):
            ek, e = t.entry_for(key)
            if e is None:
                continue
            j = i
            while j > 0 and lines[j - 1].lstrip().startswith("#["):
                j -= 1
            end = j  # first line after the doc block
            k = end
            while k > 0 and lines[k - 1].lstrip().startswith("///"):
                k -= 1
            start = k
            block = lines[start:end]
            for n, l in enumerate(block):
                if l.strip() == "/// # References":
                    block = block[: n - 1] if n and block[n - 1].strip() == "///" else block[:n]
                    break
            new = [*block, f"{ind}///", f"{ind}/// # References", f"{ind}///"]
            new += [f"{ind}/// {x}".rstrip() for x in refs_block(t, key, ek, e)]
            lines[start:end] = new
        out[path] = "\n".join(lines) + "\n"
    return out


def render_bib(t: Tree) -> str:
    """Return the BibTeX text of the works."""
    out = []
    for k, w in t.works.items():
        typ = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
        out.append(f"@{typ}{{{k},")
        out.append("  author = {" + " and ".join(w["authors"]) + "},")
        out.append("  title = {" + w["title"] + "},")
        out.append(f"  year = {{{w['year']}}},")
        for f in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if f in w:
                out.append(f"  {'journal' if f == 'container' else f} = {{{w[f]}}},")
        out.append("}")
        out.append("")
    return "\n".join(out)


def read_words(s: str) -> str:
    """Return a plain-words sentence for a read state."""
    return {
        "none": "nobody has read it: the work is listed, no formula was taken from its text",
        "via": "read through another work",
        "direct": "read by the author of the spec",
    }[s]


def render_page(t: Tree) -> str:
    """Return the text of the bibliography page."""
    state = work_read_state(t)
    users = {k: [] for k in t.works}
    for key, e in t.funcs.items():
        for r in e.get("refs", []):
            users.setdefault(r["work"], []).append(key)
    out = [
        "# Bibliography",
        "",
        "This page is written by `python3 -I tools/bibliography.py --write`. Do not edit it by hand.",
        "Each work shows the functions that use it and whether its text was read.",
        "",
    ]
    for k, w in t.works.items():
        out.append(f"## {k}")
        out.append("")
        out.append(
            f"{author_text(w)}. *{w['title']}*, {w['year']}. Kind: {w['kind']}. Checked: {w['checked']}."
        )
        out.append("")
        out.append(f"Read state: {state[k]} ({read_words(state[k])}).")
        out.append("")
        out.append("Functions: " + (", ".join(f"`{u}`" for u in users[k]) or "none") + ".")
        out.append("")
    return "\n".join(out)


def counts(t: Tree) -> tuple[int, int]:
    """Return the number of public functions and of complete ones."""
    keys = sorted(t.pub)
    done = sum(1 for k in keys if t.complete(*t.entry_for(k)))
    return len(keys), done


def render_readme(t: Tree, text: str) -> str:
    """Return the README text with the register line."""
    n, done = counts(t)
    line = (
        f"{BEGIN}\n**Sources:** {n} public functions; {done} have a complete source or derivation, "
        f"{n - done} are open gaps. See [docs/pages/bibliography.md](https://github.com/ricemath/ricemath-padic/blob/main/docs/pages/bibliography.md).\n{END}"
    )
    if BEGIN in text and END in text:
        return re.sub(
            re.escape(BEGIN) + ".*?" + re.escape(END), lambda _: line, text, flags=re.DOTALL
        )
    lines = text.split("\n")
    for i, l in enumerate(lines):
        if l.startswith("**Ada install:**"):
            lines[i + 1 : i + 1] = ["", line]
            return "\n".join(lines)
    return text.rstrip("\n") + "\n\n" + line + "\n"


def render_functions_page(t: Tree, text: str) -> str:
    """Return the user page with a Sources line for each function."""
    lines = text.split("\n")
    out = []
    seen = {}
    cur = None
    for l in lines:
        if l.startswith("**Sources:**"):
            if out and out[-1] == "":
                out.pop()
            continue
        if l.startswith("### "):
            name = l[4:].strip()
            seen[name] = seen.get(name, 0) + 1
            cur = (name, seen[name])
        if l.startswith("**Method:**") and cur:
            out.append(l)
            name, nth = cur
            key = None
            if name in t.pub and nth == 1:
                key = name
            elif "Padic::" + name in t.pub:
                key = "Padic::" + name
            elif name in t.pub:
                key = name
            if key:
                ek, e = t.entry_for(key)
                if e is not None:
                    out.append("")
                    out.append(sources_line(t, ek, e))
            continue
        out.append(l)
    return "\n".join(out)


def expected(t: Tree) -> dict:
    """Return the text that --write gives, for each written file."""
    files = {}
    files[t.root / "docs/bibliography/works.bib"] = render_bib(t)
    files[t.root / "docs/pages/bibliography.md"] = render_page(t)
    files.update(render_rustdoc(t))
    fp = t.root / "docs/pages/functions.md"
    if fp.exists():
        files[fp] = render_functions_page(t, fp.read_text(encoding="utf-8"))
    rp = t.root / "README.md"
    files[rp] = render_readme(t, read_text(rp))
    return files


def main(argv=None) -> int:
    """Run --check or --write and return the exit code."""
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--check", action="store_true")
    g.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    a = ap.parse_args(argv)
    t = Tree(a.root)
    if a.write:
        for p, text in expected(t).items():
            if read_text(p) != text:
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(text, encoding="utf-8")
        return 0
    errs = check_register(t)
    if not errs:
        for p, text in expected(t).items():
            if read_text(p) != text:
                errs.append(
                    f"{p.relative_to(t.root)}: differs from what --write gives; run tools/bibliography.py --write"
                )
    for e in errs:
        print("bibliography: " + e, file=sys.stderr)
    if not errs:
        n, done = counts(t)
        print(f"bibliography: ok, {n} functions, {done} complete, {n - done} open gaps")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
