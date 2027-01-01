step "Language gates stop with MISSING TOOL when their tool is not installed"
bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done
lang_fail=0
for pair in kotlin/gate.sh:kotlinc php/gate.sh:php swift/gate.sh:swift vb/gate.sh:dotnet; do
  script=${pair%%:*}
  tool=${pair#*:}
  if out=$(PATH="$bin" "$bin/bash" "$script" 2>&1); then
    status=0
  else
    status=$?
  fi
  if [ "$status" -ne 1 ]; then
    echo "language gate tools: $script ends with status $status, want 1" >&2
    lang_fail=1
  fi
  if ! printf '%s\n' "$out" | grep -Fxq "MISSING TOOL: $tool"; then
    echo "language gate tools: $script does not print MISSING TOOL: $tool" >&2
    lang_fail=1
  fi
done
if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "language gate tools: a language gate script has a skipped check" >&2
  lang_fail=1
fi
if [ "$lang_fail" -ne 0 ]; then
  exit 1
fi
echo "language gate tools: the four gate scripts stop on a missing tool"
