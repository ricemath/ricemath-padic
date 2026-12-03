Implement the numbered WebAssembly ABI and the 21 first-part calls.
Preserve existing C export numbering and document the complete function table.
Write native regression tests before implementation; compare exact core result bits.
Build the standalone wasm module, inspect imports, and run the project gate.
Verified the empty CodeGraph index; inspected core signatures and C detail mapping. Writing the first failing wasm test.
First native test fails because call is absent. Implementing strict scalar decoding and staged output with C-compatible errors.
