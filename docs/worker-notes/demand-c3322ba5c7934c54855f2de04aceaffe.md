Will document the existing Perl API and add a checked example and distribution checks.
Will first add tests that fail for the missing documentation and example, then implement the named files.
Will verify focused Perl tests, lint, README scope, and the project gate without changing shared code.
Added both checks first: docs check fails on missing docs and dist check fails on absent MANIFEST entries; distribution commands succeeded in a temporary copy.
