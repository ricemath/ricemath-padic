step "Random C inputs: seed replay, form checks and table"
need() { command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }; }
need python3
WORK="$(mktemp -d)"
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --table "$WORK/random.tsv"
# A header-only table is an error even when a tool accidentally reports success.
python3 -I -c 'import pathlib, sys; p = pathlib.Path(sys.argv[1]); sys.exit(0 if any(s and not s.startswith("#") for s in p.read_text().splitlines()) else "random check: table has no case")' "$WORK/random.tsv"
