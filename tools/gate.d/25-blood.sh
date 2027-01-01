step "Blood: native package contracts, check, unit tests, lint and importer"
command -v blood >/dev/null 2>&1 || { printf 'MISSING TOOL: blood\n' >&2; exit 1; }
node blood/check_modules.mjs
mkdir -p target/blood
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
blood_work=$(python3 -I - <<'PY'
from pathlib import Path
import shutil
import tempfile
root = Path.cwd()
work = Path(tempfile.mkdtemp(prefix="work-", dir=root / "target/blood"))
shutil.copytree(root / "blood", work, dirs_exist_ok=True)
print(work)
PY
)
(
    cd "$blood_work"
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood check
    nice -n 10 blood test --timeout 45
    nice -n 10 blood lint
    nice -n 10 blood build check.main -o "$blood_work/check-bin"
    table="$PWD/../table.tsv"
    nice -n 10 "$blood_work/check-bin" "$table"
    # Each corrupt table must be refused with the closing ERROR line.
    refuse() {
        if out=$(nice -n 10 "$blood_work/check-bin" "$1" 2>&1); then
            printf 'Blood replay accepted a corrupt table: %s\n' "$1" >&2
            exit 1
        fi
        case $(printf '%s\n' "$out" | tail -n 1) in
            "ERROR: the Blood functions and the table"*) ;;
            *) printf 'Blood replay ended without the ERROR line: %s\n' "$1" >&2; exit 1 ;;
        esac
    }
    sed '5d' "$table" > "$blood_work/removed.tsv"
    { cat "$table"; sed -n '5p' "$table"; } > "$blood_work/repeated.tsv"
    sed '5s/\t\([^\t]*\)$/\t9\1/' "$table" > "$blood_work/changed.tsv"
    sed '5s/^Padic_new/Padic_unknown/' "$table" > "$blood_work/unknown.tsv"
    grep -v '^padic_abs' "$table" | grep -v '^#count.padic_abs' > "$blood_work/missing.tsv"
    for variant in removed repeated changed unknown missing; do
        refuse "$blood_work/$variant.tsv"
    done
)
