Plan: PHP FFI package (php/src, composer.json), tools/gen_php.py makes declarations.h, php/gate.sh, plain-program tests, page README.
Model: kotlin/gate.sh and java ReplayTest (same TSV rows). Page sections are built from the Java page by a script.
- Started: read AGENTS, headers, Java replay, check_pages.
- wrote php/src, composer.json, gen_php.py; smoke test runs. next: tests, gate, page
- tests coverage/replay/errors/loader pass. next: gate.sh, README, page test
