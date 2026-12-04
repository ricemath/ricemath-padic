I will inspect the plan and current merged XLL work against the assigned packet.
I will complete only authorized XLL, provenance and gate integration changes.
I will exercise the harness and gate, recording failures and resulting fixes here.
The inherited XLL confuses the Excel12v wrapper and MdCallBack12 ABI; harness now models the callback argument order and Excel-owned coercion results before the source fix. Full baseline gate is running.
Focused Windows build and analysis are running with the corrected harness against the inherited implementation. A writable XDG runtime directory is supplied to Wine; no service or global setting is changed.
Added a wrapper that preserves Excel12v call order internally and calls MdCallBack12 with the host ABI. Coercion now masks ownership flags before inspecting the returned type; the red harness binary is entering Wine.
The red harness compiled and passed static checks, but Wine cannot create /run/user/1000/wine/server-* in this sandbox, even with XDG_RUNTIME_DIR set. Next I will verify the corrected Windows build and determine whether a task-local Wine temporary directory is supported.
The full gate passed Rust, fixtures, C lint/smoke and no_std checks, then staticcheck hit its read-only default cache. Restarted the unchanged gate with XDG_CACHE_HOME under target/. Wine is independently blocked by its mandatory /run/user/1000/wine socket directory; TMPDIR and XDG_RUNTIME_DIR did not relocate it.
Expanded the harness to independently check special callback numbers, argument names, function kind and one xlFree per coerced value. Result comparisons now stop before indexing a malformed returned array. The final gate is rerunning with a writable lint cache.
