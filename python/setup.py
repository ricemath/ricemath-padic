#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Build the C library with cargo and put it inside a platform wheel of pyrmathpadic."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
CRATE = "ricemath-padic-capi"


def library_name() -> str:
    """Return the shared-library file name of the C API for this platform."""
    if sys.platform == "win32":
        return "ricemath_padic_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_padic_capi.dylib"
    return "libricemath_padic_capi.so"


class BuildPyWithLibrary(build_py):
    """Run cargo, then copy the shared library into the build copy of pyrmathpadic/_lib/."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmathpadic wheel"
            raise RuntimeError(message)
        # The manifest path selects the repository root as the cargo workspace.
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE],
        )
        target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = target / triple / "release" if triple else target / "release"
        destination = Path(self.build_lib) / "pyrmathpadic" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), destination / library_name())
        # The licence files of the repository root go into the package of the wheel.
        for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
            shutil.copy2(ROOT / licence, destination.parent / licence)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: any Python 3, one native library per platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        return "py3", "none", super().get_tag()[2]


# A distribution with a native part, so the wheel is never tagged -any. setuptools calls the
# has_ext_modules() hook of the distribution class.
NATIVE_HOOKS = {"has_ext_modules": lambda _: True}
BinaryDistribution = type("BinaryDistribution", (Distribution,), NATIVE_HOOKS)


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    # Build output goes to the ignored repository target/, not into python/.
    options={
        "build": {"build_base": str(ROOT / "target" / "python-build")},
        "egg_info": {"egg_base": str(ROOT / "target")},
    },
)
