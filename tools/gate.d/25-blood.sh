step "Blood: native package contracts, check, unit tests, lint and importer"
command -v blood >/dev/null 2>&1 || { printf 'MISSING TOOL: blood\n' >&2; exit 1; }
node blood/check_modules.mjs
mkdir -p target/blood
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
    nice -n 10 "$blood_work/check-bin"
)
