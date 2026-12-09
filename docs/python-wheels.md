# pyrmathpadic wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds these wheels.

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux` for x86_64 | `cp311-abi3` |
| Linux (glibc) | aarch64 | `manylinux` for aarch64 | `cp311-abi3` |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx` for x86_64 | `cp311-abi3` |
| macOS | arm64 | `macosx` for arm64 | `cp311-abi3` |
| Windows | x64 | `win_amd64` | `cp311-abi3` |

The workflow sets `manylinux: auto`, so it does not name a minimum glibc version.
The workflow and `pyproject.toml` do not set a minimum macOS version.
Read the file name of a wheel to see its full platform tag.

## Contents

A wheel holds these parts:

- The compiled pyo3 module `pyrmathpadic._native_pyo3`, which contains the Rust code.
- The Python files of the package, which include the `ctypes` layer.
- The marker file `py.typed`.
- The type stub files `__init__.pyi` and `_native_pyo3.pyi`.

A wheel does not hold the separate C library that the `ctypes` layer loads.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow builds wheels only. It does not build a source distribution.
To build the package yourself, follow the [install guide](python-install.md).

## Releases

1. A tag `py-v<version>` starts the workflow.
2. The workflow builds all wheels and replays the test fixtures through an installed wheel.
3. The publish job checks that the tag agrees with the version in `pyproject.toml`.
4. The job publishes the wheels to PyPI with trusted publishing.

Trusted publishing uses no token and no secret.
The [release guide](python-release.md) gives the full steps.
