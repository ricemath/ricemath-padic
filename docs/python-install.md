# Install pyrmathpadic

## Requirements

- You need Python 3.11 or later (`requires-python = ">=3.11"`).
- Each wheel has the tag `cp311-abi3-<platform>`.
- One abi3 wheel serves CPython 3.11 and later on its platform.
- The [wheel notes](python-wheels.md) list the platforms.

## Install in a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathpadic
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathpadic
```

## Check the installation

Run this command. It prints `3`, because 250 holds the factor 5 three times.

```sh
python -c "import pyrmathpadic; print(pyrmathpadic.valuation(5, 250))"
```

The same check as a program:

```python
import pyrmathpadic as padic

assert padic.valuation(5, 250) == 3
```

If the registry does not have this version, build it from the source using the steps below.

## Build from source

Use these steps when no wheel matches your platform.
The release has no source distribution, so get the source from the repository.

1. Install the Rust `stable` toolchain, which `rust-toolchain.toml` names. Use Rust 1.85 or later.
2. Install maturin: `pip install "maturin>=1.9,<2"`.
3. Clone the repository: `git clone https://github.com/ricemath/ricemath-padic`.
4. Go to the package folder: `cd ricemath-padic/python`.
5. Build the wheel with the command below.
6. Install the wheel from the folder `../target/wheels` with `pip install <wheel file>`.

```sh
maturin build --quiet --release --locked --offline -o ../target/wheels
```

The option `--offline` stops all downloads.
Remove `--offline` if Cargo does not have the dependencies yet.

## Use a self-built C library

The package has a second layer that uses `ctypes` and the C library.
Python uses this layer only when the compiled module is not present.
One example is an import from the `python/` folder of the source tree.

1. In the repository root, build the library: `cargo build --release --locked -p ricemath-padic-capi`.
2. Set the environment variable `RICEMATH_PADIC_LIB` to the full path of the library file.
3. Set `PYTHONPATH` to the `python/` folder of the repository.

The library file is in `target/release/`.
Its name is `libricemath_padic_capi.so` on Linux and `libricemath_padic_capi.dylib` on macOS.
Its name is `ricemath_padic_capi.dll` on Windows.
The compiled module does not read `RICEMATH_PADIC_LIB`.

If the `ctypes` layer finds no library, the import raises `LibraryNotFoundError`.
This class is a subclass of `OSError`.
The message has this form:

```text
RICEMATH_PADIC_LIB=None; installed library: <path>; repository library: <path>; <load errors>
```

## Uninstall

```sh
pip uninstall pyrmathpadic
```
