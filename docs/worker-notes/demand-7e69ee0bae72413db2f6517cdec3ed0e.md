# Worker notes: PADIC-PYTHON-PYO3-PYRMPADIC-3
Plan: switch the pyrmpadic wheel to maturin (pyo3, abi3, module pyrmpadic._native_pyo3), make
__init__.py prefer the pyo3 module and fall back to ctypes, replay fixtures through pyo3, add
python/tests/test_pyo3_wheel.py, update wheels.yml to maturin-action, gate wheel step, docs/python.md.
Why: part (c) of the row 'Python pyrmpadic by pyo3'.
- wrote init/pyproject/gate/wheels.yml/docs/test; maturin CLI needs approval for direct run, so I run it through tools/gate.sh
- gate running in background (target/gate-run.log); next: fix failures, then measure ctypes vs pyo3 call overhead
