step "Random C inputs: independent mpmath reference"
need() { command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }; }
need python3
python3 -I tools/random_check.py --reference --complete
