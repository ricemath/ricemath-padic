I will inspect the existing Go port and the Rust specifications for the final 17 functions.
I will write failing Go coverage first, then implement within the six assigned Go files.
I will verify fixture replays, API parity, focused race tests, and the repository gate.
Only the assigned Go files and this required worker note will be changed.
The merged files contain all requested implementations and property ports; focused race tests and the first gate run are in progress.
Corrected PadicAbs from a mutable exported function variable to the required public function; checking lint compatibility and the existing replay tests.
