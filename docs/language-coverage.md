# Language coverage

Each language folder of this library should have the same functions as the C header
`capi/include/ricemath_padic.h`. A function that a language does not have is in
`tools/language_gaps.txt` until someone writes it. A function that a language cannot have, for a
technical reason, is a row in the table below with that reason. The check
`tools/check_language_functions.py` compares the header with each language folder and fails when a
function is absent and has no row and no line in the list.

| language | function | reason |
| --- | --- | --- |
