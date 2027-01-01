step "Batch: C array ABI and Python double buffers"
python3 -I tools/gen_batch.py --check
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/batch.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/capi/batch
target/capi/batch
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" python3 python/tests/test_batch_buffers.py
