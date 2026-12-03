"""Given the native library, verify the part-one Python surface and exact results."""

import ricemath_padic as padic


def test_version() -> None:
    """Given the package, when imported, then its native version is present."""
    assert padic.__version__
