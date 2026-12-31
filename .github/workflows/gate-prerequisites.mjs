import './platform-template.mjs';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = 'c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint node perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function listed(kind) {
  const match = gate.match(new RegExp(`for ${kind} in ([^;]+); do`));
  assert.ok(match, `gate lists ${kind}s`);
  return match[1].trim().split(/\s+/);
}

function stepScript(name) {
  const marker = `step "${name}"`;
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, `gate contains ${name}`);
  const end = gate.indexOf('\nstep "', start + marker.length);
  assert.ok(end > start);
  return gate.slice(start + marker.length, end);
}

function runPin(cwd) {
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${stepScript('workflow actions are pinned by full commit hash')}`], {
    cwd,
    encoding: 'utf8',
    timeout: 5000,
  });
}

function runGate(bin, options) {
  const stub = (name, body) => {
    const path = join(bin, name);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  };
  for (const tool of tools) {
    if (tool !== options.missingTool) stub(tool, 'exit 0');
  }
  if (options.missingTool !== 'cargo') {
    stub('cargo', options.component
      ? `if [[ "$1" == "${options.component}" ]]; then exit 1; fi\nexit 0`
      : 'echo "unexpected cargo invocation" >&2\nexit 73');
  }
  if (options.missingTool !== 'rustup') {
    const names = targets.filter((target) => target !== options.missingTarget).join(' ');
    stub('rustup', options.rustupFails ? 'exit 9' : `printf '%s\\n' ${names}`);
  }
  if (options.module === 'pytest') stub('python3', 'exit 1');
  else if (options.module) stub('perl', `[[ "$1" != "-M${options.module}" ]]`);
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  return spawnSync('/bin/bash', ['tools/gate.sh'], {
    cwd: root,
    env: { HOME: bin, PATH: bin },
    encoding: 'utf8',
    timeout: 5000,
  });
}

function expectFailure(options, message) {
  const bin = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const result = runGate(bin, options);
    const output = `${result.stdout ?? ''}${result.stderr ?? ''}${result.error ?? ''}`;
    assert.equal(result.status, 1, output);
    assert.ok(output.includes(`gate: ERROR: ${message}`), output);
    assert.doesNotMatch(output, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  } finally {
    rmSync(bin, { recursive: true, force: true });
  }
}

test('gate prerequisite names match the block', () => {
  assert.deepEqual(listed('tool'), tools);
  assert.deepEqual(listed('target'), targets);
  const skipped = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.deepEqual(skipped, [
    'if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"',
    '  echo "SKIPPED: maturin is not installed"',
    '  echo "SKIPPED: node or excel/tools/addin.mjs missing"',
    '    echo "SKIPPED: @types/node missing (Excel test types)"',
    '  echo "SKIPPED: tsc missing"',
    '  echo "SKIPPED: eslint or typescript-eslint missing"',
    '  echo "SKIPPED: prettier missing"',
    '  echo "SKIPPED: node, excel/manifest.xml or excel/tools/addin.mjs missing"',
    '  echo "SKIPPED: node or wasm target missing"',
    '  echo "SKIPPED: node, tsc or excel/tools/addin.mjs missing"',
  ]);
  assert.doesNotMatch(gate, /\bhave(_go)?\s*\(\)/);
});

function runExcel(cwd, bin, script) {
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${script}`], {
    cwd,
    env: { HOME: bin, PATH: bin, RICEMATH_JS_TOOLS: bin },
    encoding: 'utf8',
    timeout: 5000,
  });
}

test('Given missing optional Excel tools, when Excel steps run, then they skip and finish green', () => {
  const folder = mkdtempSync(join(tmpdir(), 'gate-excel-'));
  try {
    const bin = join(folder, 'bin');
    mkdirSync(bin);
    mkdirSync(join(folder, 'excel'));
    symlinkSync('/usr/bin/grep', join(bin, 'grep'));
    // The Ada step (ada/run_tests.sh) needs gprbuild and AUnit and is not run in this
    // sandbox PATH; it is excluded here, and the final line is printed in its place.
    const excel = gate.slice(gate.indexOf('JS_TOOLS='), gate.indexOf('# Ada: the AUnit'));
    const result = runExcel(folder, bin, `${excel}\nprintf '\\nGATE GREEN\\n'`);
    assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
    assert.equal(result.stderr, '');
    assert.deepEqual(result.stdout.split('\n').filter((line) => line.startsWith('SKIPPED:')), [
      'SKIPPED: node or excel/tools/addin.mjs missing',
      'SKIPPED: tsc missing',
      'SKIPPED: eslint or typescript-eslint missing',
      'SKIPPED: prettier missing',
      'SKIPPED: node, excel/manifest.xml or excel/tools/addin.mjs missing',
      'SKIPPED: node or wasm target missing',
      'SKIPPED: node, tsc or excel/tools/addin.mjs missing',
    ]);
    assert.match(result.stdout, /\nGATE GREEN\n$/);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('Given an invalid Excel lint exception, when lint tools are absent, then the gate names its line', () => {
  const folder = mkdtempSync(join(tmpdir(), 'gate-excel-lint-'));
  try {
    const bin = join(folder, 'bin');
    mkdirSync(bin);
    mkdirSync(join(folder, 'excel'));
    symlinkSync('/usr/bin/grep', join(bin, 'grep'));
    const script = stepScript('Excel: eslint (typescript-eslint strict) and prettier --check');
    for (const comment of ['// eslint-disable-next-line', '// eslint-disable-next-line no-console']) {
      writeFileSync(join(folder, 'excel/invalid.ts'), `${comment}\n`);
      const result = runExcel(folder, bin, script);
      assert.equal(result.status, 1, `${result.stdout ?? ''}${result.stderr ?? ''}`);
      assert.match(result.stdout, /excel\/invalid.ts:1:/);
      assert.match(result.stdout, /FAIL: eslint-disable requires named rules/);
    }
    writeFileSync(join(folder, 'excel/invalid.ts'), '// eslint-disable-next-line no-console -- test reason\n');
    const valid = runExcel(folder, bin, script);
    assert.equal(valid.status, 0, `${valid.stdout ?? ''}${valid.stderr ?? ''}`);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

for (const tool of tools) {
  test(`Given a PATH without ${tool}, when tools/gate.sh runs, then it exits 1 before cargo`, () => {
    expectFailure({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
}

for (const target of targets) {
  test(`Given rustup without ${target}, when tools/gate.sh runs, then it exits 1`, () => {
    expectFailure(
      { missingTarget: target },
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}

test('Given rustup target list fails, when tools/gate.sh runs, then it reports the failure', () => {
  expectFailure({ rustupFails: true }, 'cannot list installed Rust targets');
});

for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`Given perl without ${module}, when tools/gate.sh runs, then it exits 1`, () => {
    expectFailure({ module }, `required Perl module ${module} is missing`);
  });
}

test('Given python3 without pytest, when tools/gate.sh runs, then it exits 1', () => {
  expectFailure({ module: 'pytest' }, 'required Python module pytest is missing');
});

for (const component of ['fmt', 'clippy']) {
  test(`Given cargo ${component} --version fails, when tools/gate.sh runs, then it exits 1`, () => {
    const name = component === 'fmt' ? 'rustfmt' : 'clippy';
    expectFailure({ component }, `required Rust component ${name} is not installed`);
  });
}

test('Given real or missing workflows, when the pin step runs, then it passes', () => {
  const result = runPin(root);
  assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
  const empty = mkdtempSync(join(tmpdir(), 'gate-workflows-'));
  try {
    const missing = runPin(empty);
    assert.equal(missing.status, 0, `${missing.stdout ?? ''}${missing.stderr ?? ''}`);
  } finally {
    rmSync(empty, { recursive: true, force: true });
  }
});

function runRelease(cwd) {
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${stepScript('release files: CITATION.cff and .zenodo.json')}`], {
    cwd,
    encoding: 'utf8',
    timeout: 5000,
  });
}

test('Given the real release files, when the release step runs, then empty owner fields pass', () => {
  const result = runRelease(root);
  assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
});

test('Given explicit empty owner fields in CITATION.cff, when the release step runs, then it passes', () => {
  const folder = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    const cff = readFileSync(join(root, 'CITATION.cff'), 'utf8');
    writeFileSync(join(folder, 'CITATION.cff'), `${cff}\norcid: ""\ndoi: ""\ndate-released: ""\n`);
    writeFileSync(join(folder, '.zenodo.json'), readFileSync(join(root, '.zenodo.json')));
    const result = runRelease(folder);
    assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

for (const [name, mutate] of [
  ['CITATION.cff doi', (cff, zenodo) => [`${cff}\ndoi: "filled"\n`, zenodo]],
  ['CITATION.cff orcid', (cff, zenodo) => [cff.replace('    given-names:', '    orcid: "filled"\n    given-names:'), zenodo]],
  ['CITATION.cff date-released', (cff, zenodo) => [`${cff}\ndate-released: "filled"\n`, zenodo]],
  ['CITATION.cff version', (cff, zenodo) => [cff.replace('cff-version: 1.2.0', 'cff-version: 1.1.0'), zenodo]],
  ['CITATION.cff license', (cff, zenodo) => [cff.replace('MIT OR Apache-2.0', 'MIT'), zenodo]],
  ['.zenodo.json doi', (cff, zenodo) => [cff, { ...zenodo, doi: 'filled' }]],
  ['.zenodo.json publication_date', (cff, zenodo) => [cff, { ...zenodo, publication_date: 'filled' }]],
  ['.zenodo.json creator orcid', (cff, zenodo) => [cff, { ...zenodo, creators: [{ name: 'Rice, Kevin J.', orcid: 'filled' }] }]],
  ['.zenodo.json title', (cff, zenodo) => [cff, { ...zenodo, title: 'different' }]],
  ['.zenodo.json license', (cff, zenodo) => [cff, { ...zenodo, license: 'MIT' }]],
]) {
  test(`Given filled or invalid ${name}, when the release step runs, then it fails`, () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-release-'));
    try {
      const [cff, zenodo] = mutate(
        readFileSync(join(root, 'CITATION.cff'), 'utf8'),
        JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8')),
      );
      writeFileSync(join(folder, 'CITATION.cff'), cff);
      writeFileSync(join(folder, '.zenodo.json'), JSON.stringify(zenodo));
      const result = runRelease(folder);
      assert.equal(result.status, 1, `${result.stdout ?? ''}${result.stderr ?? ''}`);
      assert.match(result.stderr, /gate: ERROR: release files/);
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });
}

const packageStep = 'crates.io package: file list and size';
let packageList;

function realPackageList() {
  if (packageList === undefined) {
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: root,
      encoding: 'utf8',
      timeout: 50000,
    });
    assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
    packageList = result.stdout.split('\n').filter((line) => line.trim() !== '');
  }
  return packageList;
}

function runPackage(lines, exitCode = 0) {
  const folder = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(folder, 'bin');
    mkdirSync(bin);
    writeFileSync(join(folder, 'list.txt'), `${lines.join('\n')}\n`);
    const stub = join(bin, 'cargo');
    writeFileSync(stub, `#!/bin/sh\ncat "${join(folder, 'list.txt')}"\nexit ${exitCode}\n`);
    chmodSync(stub, 0o755);
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${stepScript(packageStep)}`], {
      cwd: folder,
      encoding: 'utf8',
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      timeout: 10000,
    });
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when the package step runs, then it passes', () => {
  const result = runPackage(realPackageList());
  assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('Given an extra path tools/gate.sh, when the package step runs, then it fails and names it', () => {
  const result = runPackage([...realPackageList(), 'tools/gate.sh']);
  assert.equal(result.status, 1, `${result.stdout ?? ''}${result.stderr ?? ''}`);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: .*tools\/gate\.sh/);
});

test('Given a list without LICENSE-MIT, when the package step runs, then it fails', () => {
  const result = runPackage(realPackageList().filter((line) => line !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, `${result.stdout ?? ''}${result.stderr ?? ''}`);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: .*LICENSE-MIT/);
});

test('Given a cargo that exits 1, when the package step runs, then it fails', () => {
  const result = runPackage(realPackageList(), 1);
  assert.equal(result.status, 1, `${result.stdout ?? ''}${result.stderr ?? ''}`);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.equal((workflow.match(/^on:/gm) ?? []).length, 1);
  assert.doesNotMatch(workflow, /pull_request|schedule/);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.doesNotMatch(workflow, /secrets\./, 'no stored secret');
  assert.match(workflow, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-sky$/m);
  const publish = workflow.indexOf('\n  publish-crate:\n');
  const check = workflow.indexOf('\n  check:\n');
  assert.ok(check > 0 && publish > check, 'jobs check and publish-crate');
  const checkJob = workflow.slice(check, publish);
  const publishJob = workflow.slice(publish + 1);
  assert.doesNotMatch(checkJob, /id-token/, 'check job has no id-token');
  assert.doesNotMatch(checkJob, /environment:/, 'check job has no environment');
  assert.doesNotMatch(checkJob, /tools\/gate\.sh/, 'check job does not run the full gate');
  assert.match(checkJob, /^      - run: cargo test --workspace --locked --release$/m);
  assert.match(publishJob, /^    needs: check$/m);
  assert.match(publishJob, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publishJob, /^    environment: crates-io$/m);
  assert.equal((publishJob.match(/id-token: write/g) ?? []).length, 1, 'id-token only in publish-crate');
  assert.match(publishJob, /^      id-token: write$/m);
  assert.deepEqual(workflow.match(/CARGO_REGISTRY_TOKEN:.*$/gm) ?? [],
    ['CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}'], 'one token, from steps.auth');
  assert.match(publishJob, /^        id: auth$/m);
  assert.match(publishJob, /^        uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v\S+$/m);
  const steps = publishJob.split(/^    steps:\n/m);
  assert.equal(steps.length, 2, 'publish-crate has steps');
  const publishSteps = steps[1].split(/^      - /m).slice(1)
    .filter((step) => /^run: cargo publish --locked$/m.test(step));
  assert.equal(publishSteps.length, 1, 'one cargo publish step');
  const publishStep = publishSteps[0];
  assert.match(publishStep, /^        if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(publishStep, /^        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m, 'publish step token env');
  assert.match(publishJob, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.equal((publishJob.match(/if: steps\.exists\.outputs\.found == 'false'/g) ?? []).length, 3); // the crates.io and the semver steps, and the publish step
  for (const line of workflow.split('\n').filter((text) => /^\s*(?:-\s*)?uses:/.test(text))) {
    assert.match(line, /@[0-9a-f]{40} # \S+$/);
  }
  const ci = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  for (const line of ci.split('\n').filter((text) => /uses: actions\/checkout@/.test(text))) {
    assert.ok(workflow.includes(line.trim()), `release uses ${line.trim()}`);
  }
}

test('Given the release workflow, when checked, then a v tag publishes with trusted publishing and no stored token', () => {
  checkReleaseWorkflow(readFileSync(join(root, '.github/workflows/release.yml'), 'utf8'));
});

test('Given a stored secret token, id-token in the check job, or no environment, when checked, then the workflow fails', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  checkReleaseWorkflow(workflow);
  const secretToken = workflow.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}');
  const idInCheck = workflow.replace('      id-token: write\n', '')
    .replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  const noEnvironment = workflow.replace('    environment: crates-io\n', '');
  const runsGate = workflow.replace('      - run: cargo fetch --locked\n',
    '      - run: cargo fetch --locked\n      - run: nice -n 10 tools/gate.sh\n');
  for (const invalid of [secretToken, idInCheck, noEnvironment, runsGate]) {
    assert.notEqual(invalid, workflow, 'mutation changed the text');
    assert.throws(() => checkReleaseWorkflow(invalid));
  }
});

test('Given the CI workflow, when read, then push and PR run setup, prerequisites and the gate', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m);
  assert.match(workflow, /^concurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24.04$/m);
  assert.doesNotMatch(workflow, /setup-node|setup-go|rustup|apt-get|npm install/);
  const commands = [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const command of commands) {
    const index = workflow.indexOf(command);
    assert.ok(index > previous, `workflow runs ${command} in order`);
    previous = index;
  }
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  const result = runPin(root);
  assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
});

const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
// The gate image has every tool, so the setup must install none of them.
const installers = [
  /\bapt(-get)?\b/,
  /\bnpm\s+install\b/,
  /\bpip3?\s+install\b/,
  /\bgo\s+install\b/,
  /\brustup\s+(target|component|toolchain)\s+add\b/,
  /\brustup\s+toolchain\s+install\b/,
  /\bcargo\s+install\b/,
  /\bsudo\b/,
];

test('Given the gate setup script, when read, then it installs no tool', () => {
  for (const pattern of installers) {
    assert.doesNotMatch(setup, pattern, `setup must not match ${pattern}`);
  }
});

test('Given a tool installation added to the setup, when the check runs, then it fails', () => {
  const withInstall = `${setup}\nsudo apt-get install -y cppcheck\n`;
  assert.ok(installers.some((pattern) => pattern.test(withInstall)));
});

test('Given every Cargo.lock of the repository, when the setup is read, then it fetches each one', () => {
  const list = spawnSync('git', ['ls-files', '*Cargo.lock'], { cwd: root, encoding: 'utf8' });
  assert.equal(list.status, 0, list.stderr);
  const locks = list.stdout.split('\n').filter(Boolean);
  assert.ok(locks.includes('python/pyo3/Cargo.lock'));
  assert.match(setup, /for lock in \$\(git ls-files '\*Cargo\.lock'\); do/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

test('Given the CI gate job, when read, then it uses the gate image by digest, a full checkout and safe.directory', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.match(workflow, /ghcr\.io\/ricemath\/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed$/m);
  assert.match(workflow, /^      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0$/m);
  assert.match(workflow, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
});

test('Given the gate job image, when checked, then a tag instead of a digest fails', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  const byTag = workflow.replace(/@sha256:[0-9a-f]{64}$/m, ':latest');
  assert.notEqual(byTag, workflow);
  assert.doesNotMatch(byTag, /ricemath-gate@sha256:/);
});

test('Given an unpinned uses line, when the pin step runs, then it fails', () => {
  const folder = mkdtempSync(join(tmpdir(), 'gate-workflows-'));
  try {
    mkdirSync(join(folder, '.github/workflows'), { recursive: true });
    const file = join(folder, '.github/workflows/ci.yml');
    writeFileSync(file, 'steps:\n  - uses: actions/checkout@v4\n');
    const unpinned = runPin(folder);
    assert.equal(unpinned.status, 1, `${unpinned.stdout ?? ''}${unpinned.stderr ?? ''}`);
    assert.match(`${unpinned.stderr ?? ''}`, /full commit hash/);
    writeFileSync(file, `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`);
    const pinned = runPin(folder);
    assert.equal(pinned.status, 0, `${pinned.stdout ?? ''}${pinned.stderr ?? ''}`);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('Given optional MATLAB tools, when dispatch is checked, then each uses an existing command lookup', () => {
  const matlab = gate.slice(gate.indexOf('step "MATLAB: generated'), gate.indexOf('JS_TOOLS='));
  assert.doesNotMatch(matlab, /\bhave\s/);
  for (const tool of ['mh_style', 'mh_lint', 'mh_metric', 'mkoctfile', 'octave']) {
    assert.ok(matlab.includes(`command -v ${tool} >/dev/null 2>&1`), tool);
  }
});

for (const failing of [undefined, 'mh_style', 'mh_lint', 'mh_metric']) {
  test(`Given MATLAB tools ${failing ? `with failing ${failing}` : 'absent'}, when lint runs, then ${failing ? 'the failure propagates' : 'no command error occurs'}`, () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-matlab-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      mkdirSync(join(folder, 'matlab'));
      symlinkSync('/usr/bin/grep', join(bin, 'grep'));
      if (failing) {
        for (const tool of ['mh_style', 'mh_lint', 'mh_metric']) {
          const path = join(bin, tool);
          writeFileSync(path, `#!/bin/bash\nexit ${tool === failing ? 17 : 0}\n`);
          chmodSync(path, 0o755);
        }
      }
      const result = runExcel(folder, bin, stepScript('MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)'));
      assert.equal(result.status, failing ? 17 : 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
      assert.equal(result.stderr, '');
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });
}

test('Given the checkout, when the standalone Go archive is extracted, then its module and sources are preserved', () => {
  const folder = mkdtempSync(join(tmpdir(), 'gate-go-archive-'));
  try {
    const script = stepScript('Go: the module alone (a copy of go/ outside the repository)');
    const start = script.indexOf('git archive ');
    const end = script.indexOf('\n(cd ', start);
    assert.ok(start >= 0 && end > start);
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${script.slice(start, end)}`], {
      cwd: root,
      env: { ...process.env, tmp: folder },
      encoding: 'utf8',
      timeout: 5000,
    });
    assert.equal(result.status, 0, `${result.stdout ?? ''}${result.stderr ?? ''}`);
    assert.equal(readFileSync(join(folder, 'go/go.mod'), 'utf8'), readFileSync(join(root, 'go/go.mod'), 'utf8'));
    assert.equal(readFileSync(join(folder, 'go/internal/fixture/fixture.go'), 'utf8'), readFileSync(join(root, 'go/internal/fixture/fixture.go'), 'utf8'));
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
