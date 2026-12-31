step "Assistant descriptions: coverage, examples, question search and package resource"
PYTHONPATH=python RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" python3 tools/check_assistant.py pyrmathpadic --self-test
PYTHONPATH=python RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" python3 tools/check_assistant.py pyrmathpadic
