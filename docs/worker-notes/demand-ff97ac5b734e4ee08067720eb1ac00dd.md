Implement the 15 C exports in capi/src/lib.rs using the existing caller-owned error detail helpers.
Read repository rules and core signatures, then add failing boundary tests before implementation.
Check exact core equivalence, error argument mapping, null pointers, and detail replacement.
Run focused C library tests and tools/gate.sh; keep all implementation changes in the assigned file.
