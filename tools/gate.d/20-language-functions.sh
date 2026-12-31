step "Language functions compared with the C header and the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
cargo build --offline --locked $J --release -p ricemath-padic-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_padic_capi.so
