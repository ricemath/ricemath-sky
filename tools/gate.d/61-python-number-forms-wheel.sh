step "Python: installed wheel number forms and compiled backend bits"
if [ -x target/wheel-venv/bin/python ]; then
  (
    cd target/wheel-run
    env -u PYTHONPATH -u RICEMATH_SKY_LIB PYTHONDONTWRITEBYTECODE=1 PYRMATHSKY_EXPECT_BACKEND=pyo3 \
      "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
      "$OLDPWD/python/tests/test_number_forms.py"
  )
fi
