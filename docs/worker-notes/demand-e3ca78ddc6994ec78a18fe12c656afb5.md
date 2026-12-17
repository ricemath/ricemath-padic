Plan: resolve review finding "required R package testthat is missing" in tools/gate.sh.
Gate appends rlang/bin after PATH, so a system Rscript without testthat hides the rlang one that has it.
Fix: the R check and step fall back to $HOME/.local/rlang/bin when PATH R lacks testthat; then run the gate.
Gate prerequisite test: R/Rscript were missing from its TOOLS list and from gate-setup.sh; added both. Next: full gate.
