step "Assistant: descriptions, examples and question search (tools/check_assistant.py)"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so" python3 tools/check_assistant.py pyrmathcubiceos --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so" python3 tools/check_assistant.py pyrmathcubiceos
