Plan: resolve review finding "required R package testthat is missing" in tools/gate.sh.
Gate appends rlang/bin after PATH, so a system Rscript without testthat hides the rlang one that has it.
Fix: the R check and step fall back to $HOME/.local/rlang/bin when PATH R lacks testthat; then run the gate.
Gate prerequisite test: R/Rscript were missing from its TOOLS list and from gate-setup.sh; added both. Next: full gate.
- 2026-12-17T15:27:29Z launcher: no commit for 61 s; 212 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
- 2026-12-17T15:28:35Z launcher: no commit for 61 s; 277 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
- 2026-12-17T15:29:40Z launcher: no commit for 60 s; 342 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
- 2026-12-17T15:30:45Z launcher: no commit for 60 s; 407 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
- 2026-12-17T15:31:50Z launcher: no commit for 62 s; 473 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
- 2026-12-17T15:32:53Z launcher: no commit for 60 s; 535 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
- 2026-12-17T15:34:03Z launcher: no commit for 62 s; 606 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
- 2026-12-17T15:35:07Z launcher: no commit for 61 s; 669 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, tools/gate.sh.
10-min foreground gate timed out while building (cold cache); rerunning in background.
- 2026-12-17T15:37:49Z launcher: no commit for 61 s; 832 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, r/src/ricemathpadic.so, r/src/wrap.o, tools/gate.sh.
R replay failed on InvalidInput:out rows (C buffer capacity, no R argument for it): skip them in the test.
Fixed r/src/wrap.c roots_mod_p buffer (was sized by p, needs degree). Next: full gate.
- 2026-12-17T15:41:44Z launcher: no commit for 60 s; 1067 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, r/src/.gitignore, r/src/wrap.c, r/tests/testthat/test-replay.R, tools/gate.sh.
- 2026-12-17T15:42:48Z launcher: no commit for 61 s; 1131 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-e3ca78ddc6994ec78a18fe12c656afb5.md, r/src/.gitignore, r/src/wrap.c, r/tests/testthat/test-replay.R, tools/gate.sh.
