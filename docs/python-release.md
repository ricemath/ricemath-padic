# Releasing pyrmathpadic to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and, on a tag `py-v<version>`, publishes
them to PyPI with trusted publishing (no token, no secret). Nothing is uploaded by a commit or a merge;
only a pushed `py-v*` tag starts the publish job.

## One-time setup: the PyPI trusted publisher

The trusted publisher must exist on PyPI before the first tag is pushed. Add it on the PyPI project
`pyrmathpadic` (pending publisher if the project does not exist yet) with these fields:

- PyPI project: `pyrmathpadic`
- Owner: `ricemath`
- Repository: `ricemath-padic`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (the `[project]` table).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.0` for version `0.1.0`.
4. The workflow builds the wheels for every platform. The publish job stops unless the tag equals
   `py-v` plus the `version` in `python/pyproject.toml`, and unless every file in `dist` starts with
   `pyrmathpadic-`.

The Rust crate tag `v*` does not start this workflow.
