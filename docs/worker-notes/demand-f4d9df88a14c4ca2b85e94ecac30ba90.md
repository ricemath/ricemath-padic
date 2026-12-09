# Worker notes: PADIC-PYPI-PUBLISH-ACTION-REAL-PIN

- Plan: replace the old pypa/gh-action-pypi-publish pin in .github/workflows/wheels.yml with v1.14.3 sha 7245906f.
- Add tools/check_action_pins.py (stdlib, --self-test) that fails on the old pin and on non-40-hex uses refs; call it from tools/gate.sh.
- Then run the gate, then actionlint if it exists on this machine.
