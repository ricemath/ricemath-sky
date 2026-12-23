import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

const root = new URL('../../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');
const workflow = (name) => read(`.github/workflows/${name}.yml`);
const template = (name) => read(`docs/sources/ci-template/${name}.yml`);
const adapt = (text) => text.replaceAll('ricemath-roots', 'ricemath-sky')
  .replaceAll('ricemath_roots', 'ricemath_sky').replaceAll('pyrmathroots', 'pyrmathsky')
  .replace(/^  LIB_REPLAY_EXAMPLE: catalog_results\n/m, '');

test('Given repository workflows, when inspected, then actions are pinned and no external workflow or retired flags remain', () => {
  for (const name of readdirSync(new URL('.github/workflows/', root)).filter((name) => /\.ya?ml$/.test(name))) {
    const text = read(`.github/workflows/${name}`);
    assert.doesNotMatch(text, /macos-1[34]\b|-march=native|target-cpu=native/, name);
    for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
      assert.match(line, /@[a-f0-9]{40} # \S+/, name);
      assert.doesNotMatch(line, /uses:.*\/\.github\/workflows\//, name);
    }
  }
});

test('Given pinned templates, when adapted for sky, then the release and archive workflows retain the template jobs', () => {
  for (const name of ['release-ci', 'c-release']) {
    assert.equal(workflow(name), adapt(template(name)));
  }
  for (const job of ['native', 'musl', 'emulated']) {
    assert.ok(workflow('release-ci').includes(`\n  ${job}:\n`));
  }
});

test('Given the wheel template, when adapted, then its matrix and build method remain and sky fixtures replay', () => {
  const text = workflow('wheels');
  const matrix = (source) => source.split('      matrix:\n')[1].split('    steps:\n')[0];
  assert.equal(matrix(text), matrix(template('wheels')));
  assert.doesNotMatch(text, /catalog|wheel_replay\.py|pyrmathroots/);
  assert.equal((text.match(/RUSTUP_TOOLCHAIN: stable|export RUSTUP_TOOLCHAIN=stable/g) ?? []).length, 3);
  assert.equal((text.match(/maturin build --release --locked --out \.\.\/wheelhouse/g) ?? []).length, 2);
  assert.equal((text.match(/python\/tests\/test_replay\.py/g) ?? []).length, 2);
  assert.equal((text.match(/--example fixture_results > fixture_results\.tsv/g) ?? []).length, 2);
  assert.equal((text.match(/PYRMATHSKY_EXPECT_BACKEND=pyo3/g) ?? []).length, 2);
  assert.equal((text.match(/importlib\.import_module\(os\.environ\["LIB_PYTHON_PACKAGE"\]\)/g) ?? []).length, 2);
  assert.ok(text.includes('python/"$LIB_PYTHON_PACKAGE"/_lib'));
  const publish = text.split('\n  publish:\n')[1];
  assert.ok(publish);
  assert.match(publish, /name: publish to PyPI/);
  assert.match(publish, /name: pypi/);
  assert.match(publish, /url: https:\/\/pypi.org\/p\/pyrmathsky/);
  assert.match(publish, /if: startsWith\(github.ref, 'refs\/tags\/py-v'\)/);
  assert.match(publish, /id-token: write/);
});

test('Given the CI guide, when read, then it records this library and its replay settings', () => {
  const text = read('docs/ci-template.md');
  for (const value of ['ricemath-sky', 'ricemath-sky-capi', 'ricemath_sky_capi',
    'ricemath_sky.h', 'ricemath-sky-wasm', 'pyrmathsky', 'fixture_results']) {
    assert.ok(text.includes(`\`${value}\``), value);
  }
  assert.ok(text.includes('15fc77b485c44db343662499f8178473234f911f'));
});


test('Given Maven workflow, when inspected, then only version tags publish with pinned actions and the C platform matrix', () => {
  const text = workflow('maven');
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(text, /environment: maven-central/);
  for (const target of workflow('c-release').matchAll(/- target: (\S+)/g))
    assert.ok(text.includes(`- target: ${target[1]}`), target[1]);
  assert.match(text, /--enable-native-access=ALL-UNNAMED/);
  assert.match(text, /BindingTest/);
  assert.match(text, /MAVEN_CENTRAL_USERNAME/);
  assert.match(text, /MAVEN_CENTRAL_PASSWORD/);
  assert.match(text, /GPG_PRIVATE_KEY/);
  assert.match(text, /GPG_PASSPHRASE/);
  assert.match(text, /already on Maven Central/);
  assert.match(text, /needs: replay/);
  assert.doesNotMatch(text, /uses: ricemath\//);
});
