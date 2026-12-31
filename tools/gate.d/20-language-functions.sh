step "Language parity: each language has the functions of the C header (self-test, check, library names)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_cubic_eos_capi.so
