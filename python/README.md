# pyrmpadic

Exact p-adic arithmetic for Python: valuations, rational expansion and reconstruction, Hensel
lifting, square and n-th roots, Teichmuller lifts, p-adic log and exp, and Morita gamma.

The wheel holds the C library of the Rust crate `ricemath-padic` and calls it through `ctypes`.
There is no runtime dependency.

```sh
pip install pyrmpadic
```

```python
import pyrmpadic
```

See `docs/python.md` of the repository for the API. Licence: MIT OR Apache-2.0.
