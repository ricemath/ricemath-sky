Plan: write excel-xll/{src/xll_abi.h,src/xll.c,src/udf_list.h,tests/harness.c,.clang-tidy}, add XLL steps to tools/gate.sh before GATE GREEN, add last item to AGENTS.md section 5.
Why: task SKY-XLL-1 (owner decision D52); own Excel C API declarations, no Microsoft SDK file.
Read capi header and fixture_results format (R name loc args code results). mingw, wine, clang-tidy, cppcheck exist on this host.
Next: write files, build with mingw, run harness under wine, then clang-tidy and cppcheck.
