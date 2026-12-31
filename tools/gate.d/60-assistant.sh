python3 tools/test_check_assistant.py
step "assistant: public functions, executable examples, question search and package resource"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" python3 tools/check_assistant.py pyrmathsky --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" python3 tools/check_assistant.py pyrmathsky
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" python3 python/tests/test_assistant.py
if [ -x target/wheel-venv/bin/python ]; then
  (
    cd target/wheel-run
    env -u PYTHONPATH -u RICEMATH_SKY_LIB "$OLDPWD/target/wheel-venv/bin/python" "$OLDPWD/python/tests/test_assistant.py"
    env -u PYTHONPATH -u RICEMATH_SKY_LIB "$OLDPWD/target/wheel-venv/bin/python" "$OLDPWD/tools/check_assistant.py" pyrmathsky
  )
fi
