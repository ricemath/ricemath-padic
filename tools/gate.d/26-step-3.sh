step "Blood: fresh native check, test, lint and bit-for-bit replay"
require_tools blood || { printf 'MISSING TOOL: blood\n' >&2; exit 1; }
node --test blood/gate_tests.mjs
node blood/check_modules.mjs
node blood/check_names.mjs
python3 -I - <<'PY'
from pathlib import Path
import shutil
root = Path('target/blood')
if root.exists():
    shutil.rmtree(root)
root.mkdir(parents=True)
shutil.copytree('blood', root / 'work', ignore=shutil.ignore_patterns('.blood'))
PY
nice -n 10 cargo run --offline --locked -j 2 --quiet --example blood_table > target/blood/table.tsv
blood_target="$PWD/target/blood"
blood_checker="$PWD/blood/check_modules.mjs"
(
    cd target/blood/work
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    # `blood check` compiles every workspace member, including bench; no benchmark runs and no time limit applies.
    nice -n 10 blood check
    if ! blood_test_output=$(nice -n 10 blood test --timeout 45); then
        printf '%s\n' "$blood_test_output" >&2
        exit 1
    fi
    printf '%s\n' "$blood_test_output"
    printf '%s\n' "$blood_test_output" | node "$blood_checker" --summary
    nice -n 10 blood lint
    nice -n 10 blood build check.main -o "$blood_target/check-bin"
    nice -n 10 blood build example.main -o "$blood_target/example-bin"
)
# The example of the page: its code must equal blood/example/main.blood and its output must equal the page.
python3 -I - blood/README.md blood/example/main.blood "$blood_target/example-expected.txt" <<'PY'
import re, sys
page, source, expected = sys.argv[1:4]
text = open(page, encoding='utf-8').read()
m = re.search(r"```blood\n(.*?)```\s*\nOutput:\s*\n\n```text\n(.*?)```", text, re.DOTALL)
if not m:
    sys.exit('Blood: the page has no example with output')
if m.group(1) != open(source, encoding='utf-8').read():
    sys.exit('Blood: the example of the page differs from blood/example/main.blood')
open(expected, 'w', encoding='utf-8').write(m.group(2))
PY
"$blood_target/example-bin" > "$blood_target/example-actual.txt"
cmp "$blood_target/example-actual.txt" "$blood_target/example-expected.txt" \
    || { printf 'Blood: the output of the example differs from the page\n' >&2; exit 1; }
printf 'Blood example: same as the page\n'
if ! blood_replay_output=$("$blood_target/check-bin" "$blood_target/table.tsv"); then
    printf '%s\n' "$blood_replay_output" >&2
    exit 1
fi
printf '%s\n' "$blood_replay_output"
python3 -I - "$blood_replay_output" <<'PY'
from pathlib import Path
import re
import sys
root = Path('target/blood')
lines = (root / 'table.tsv').read_text().splitlines(keepends=True)
rows = [i for i, line in enumerate(lines) if line.strip() and not line.startswith('#')]
total = [int(line.split('\t')[1]) for line in lines if line.startswith('#total\t')]
assert total == [len(rows)] and rows, 'Blood: inconsistent table total'
assert sys.argv[1].strip() == f'compared {len(rows)} lines', 'Blood: wrong replay count'
first = rows[0]
(root / 'removed.tsv').write_text(''.join(lines[:first] + lines[first + 1:]))
(root / 'repeated.tsv').write_text(''.join(lines + [lines[first]]))
changed = lines.copy()
# Flip one numeric result bit without changing the table shape or metadata.
fields = changed[first].rstrip('\n').split('\t')
match = re.search(r'\d+', fields[-1])
assert match, 'Blood: first result has no numeric bit to flip'
fields[-1] = fields[-1][:match.start()] + str(int(match[0]) ^ 1) + fields[-1][match.end():]
changed[first] = '\t'.join(fields) + '\n'
(root / 'changed.tsv').write_text(''.join(changed))
unknown = lines.copy()
unknown[first] = 'Padic_unknown' + unknown[first][unknown[first].index('\t'):]
(root / 'unknown.tsv').write_text(''.join(unknown))
function = lines[first].split('\t')[0]
(root / 'missing.tsv').write_text(''.join(line for line in lines
    if not line.startswith(function + '\t') and not line.startswith('#count\t' + function + '\t')))
PY
for variant in removed repeated changed unknown missing; do
    if blood_output=$("$blood_target/check-bin" "$blood_target/$variant.tsv" 2>&1); then
        printf 'Blood replay accepted a corrupt table: %s\n' "$variant" >&2
        exit 1
    fi
    if ! printf '%s\n' "$blood_output" | grep -q '^ERROR: the Blood functions and the table'; then
        printf 'Blood replay lacks the ERROR line: %s\n%s\n' "$variant" "$blood_output" >&2
        exit 1
    fi
    printf 'Blood replay refused %s table\n' "$variant"
done
