import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';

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
  // The archive workflow adds a pkg-config file, a parts list and a build proof to the template.
  const added = (text) => {
    const attest = 'actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2';
    const sbom = 'dist/ricemath-sky-capi.cdx.json';
    const proof = (title, more) => `      - name: ${title}\n        if: ${'${{ !github.event.repository.private }}'}\n`
      + `        uses: ${attest}\n        with:\n          subject-path: "dist/*.*"\n${more}`;
    const edits = [
      ['      - name: Compile and link the staged Unix libraries\n',
        "      - name: Write the pkg-config file\n        if: runner.os != 'Windows'\n"
        + '        run: python3 -I tools/c_pkg_config.py "$PACKAGE" "$LIB_CAPI_FILE"\n'
        + '      - name: Compile and link the staged Unix libraries\n'],
      ['      contents: write\n    steps:\n', '      contents: write\n      id-token: write\n      attestations: write\n    steps:\n'],
      ['      - name: Attach the verified archives to the tag release\n',
        `      - name: Parts list\n        run: python3 -I tools/make_sbom.py ricemath-sky-capi ${sbom}\n`
        + proof('Build proof', '') + proof('Proof of the parts list', `          sbom-path: ${sbom}\n`)
        + '      - name: Attach the verified archives to the tag release\n'],
      [' --clobber', ` ${sbom} --clobber`],
    ];
    return edits.reduce((out, [from, to]) => {
      assert.equal(out.split(from).length, 2, from);
      return out.replace(from, () => to);
    }, text);
  };
  assert.equal(workflow('release-ci'), adapt(template('release-ci')));
  assert.equal(workflow('c-release'), added(adapt(template('c-release'))));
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
  assert.equal((text.match(/python\/tests\/test_replay\.py/g) ?? []).length, 3);
  assert.equal((text.match(/--example fixture_results > fixture_results\.tsv/g) ?? []).length, 4);
  assert.equal((text.match(/PYRMATHSKY_EXPECT_BACKEND=pyo3/g) ?? []).length, 3);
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
  // The Maven jar has no Windows ARM64 platform yet: only the C archive has it.
  for (const target of workflow('c-release').matchAll(/- target: (\S+)/g))
    if (target[1] !== 'aarch64-pc-windows-msvc') assert.ok(text.includes(`- target: ${target[1]}`), target[1]);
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


test('Given release JDK archives, when the installer runs offline, then native executables are selected and bad checksums fail', () => {
  const result = spawnSync('python3', ['-c', `
import hashlib, io, json, os, pathlib, runpy, subprocess, tarfile, tempfile, urllib.request, zipfile
from unittest.mock import patch
script = pathlib.Path('java/ci-jdk.py').resolve()
for system, machine, expected_os, expected_arch in [
    ('Linux', 'x86_64', 'linux', 'x64'), ('Linux', 'aarch64', 'linux', 'aarch64'),
    ('Darwin', 'x86_64', 'mac', 'x64'), ('Darwin', 'arm64', 'mac', 'aarch64'),
    ('Windows', 'AMD64', 'windows', 'x64')]:
    for bad in [False, True]:
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            archive = io.BytesIO()
            name = 'jdk/bin/java.exe' if system == 'Windows' else 'jdk/Contents/Home/bin/java'
            if system == 'Windows':
                with zipfile.ZipFile(archive, 'w') as packed:
                    packed.writestr(name, b'jdk')
                filename = 'jdk.zip'
            else:
                with tarfile.open(fileobj=archive, mode='w:gz') as packed:
                    entry = tarfile.TarInfo(name)
                    entry.size = 3
                    packed.addfile(entry, io.BytesIO(b'jdk'))
                filename = 'jdk.tar.gz'
            content = archive.getvalue()
            package = {'name': filename, 'link': 'https://example.invalid/jdk',
                       'checksum': '0' * 64 if bad else hashlib.sha256(content).hexdigest()}
            def download(url, timeout):
                if 'assets/latest/' in url:
                    assert 'os=' + expected_os in url and 'architecture=' + expected_arch in url
                    return io.BytesIO(json.dumps([{'binary': {'package': package}}]).encode())
                assert url == package['link']
                return io.BytesIO(content)
            with patch.dict(os.environ, {'RUNNER_TEMP': temporary, 'GITHUB_ENV': str(root / 'env'), 'GITHUB_PATH': str(root / 'path')}), patch('platform.system', return_value=system), patch('platform.machine', return_value=machine), patch.object(urllib.request, 'urlopen', side_effect=download), patch.object(subprocess, 'run') as run:
                try:
                    runpy.run_path(str(script))
                    assert not bad
                    assert run.call_args.args[0][0].endswith(name)
                    assert 'JAVA_HOME=' in (root / 'env').read_text()
                    assert 'bin' in (root / 'path').read_text()
                except SystemExit as error:
                    assert bad and str(error) == 'JDK checksum mismatch'
                    run.assert_not_called()
print('JDK installer: five platforms and checksum rejection passed')
`], { encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
});

function mavenScript(name) {
  const step = workflow('maven').split(`      - name: ${name}\n`)[1];
  assert.ok(step, name);
  const match = step.match(/        run: \|\n((?:          .*\n|\n)+)/);
  assert.ok(match, name);
  return match[1].replace(/^          /gm, '');
}

test('Given missing publish secrets, when the publish check runs, then it names each missing environment value', () => {
  const script = mavenScript('Check required secrets');
  const secrets = { MAVEN_CENTRAL_USERNAME: 'test', MAVEN_CENTRAL_PASSWORD: 'test',
    GPG_PRIVATE_KEY: 'test', MAVEN_GPG_PASSPHRASE: 'test' };
  for (const name of Object.keys(secrets)) {
    const result = spawnSync('bash', ['-euc', script], {
      encoding: 'utf8', timeout: 5000, env: { ...process.env, ...secrets, [name]: '' },
    });
    assert.equal(result.status, 1);
    assert.match(result.stdout, new RegExp(`Missing ${name} in the maven-central environment`));
  }
  assert.equal(spawnSync('bash', ['-euc', script], {
    encoding: 'utf8', timeout: 5000, env: { ...process.env, ...secrets },
  }).status, 0);
});

test('Given existing or absent Central versions, when checked offline, then only a 404 permits publication and bad tags fail', () => {
  const script = mavenScript('Check tag and skip a version already on Maven Central');
  const python = script.split("python3 - <<'PY'\n")[1].split('\nPY')[0];
  const result = spawnSync('python3', ['-c', `
import contextlib, io, os, pathlib, tempfile, tomllib, urllib.error
from unittest.mock import patch
script = ${JSON.stringify(python)}
version = tomllib.loads(pathlib.Path('Cargo.toml').read_text())['package']['version']
for status, tag in [(200, 'v' + version), (404, 'v' + version), (500, 'v' + version), (204, 'v' + version), (404, 'v0.0.0')]:
    with tempfile.TemporaryDirectory() as temporary:
        output = pathlib.Path(temporary) / 'output'
        def response(url, timeout):
            assert f'/{version}/ricemath-sky-{version}.pom' in url
            if status not in (200, 204):
                raise urllib.error.HTTPError(url, status, 'test', {}, None)
            return contextlib.nullcontext(type('Response', (), {'status': status})())
        with patch.dict(os.environ, {'GITHUB_REF_NAME': tag, 'GITHUB_OUTPUT': str(output)}), patch('urllib.request.urlopen', side_effect=response), contextlib.redirect_stdout(io.StringIO()) as messages:
            try:
                exec(compile(script, 'central-check', 'exec'), {})
                assert status in (200, 404) and tag == 'v' + version
                assert output.read_text() == ('publish=false\\n' if status == 200 else 'publish=true\\n')
                if status == 200:
                    assert 'already on Maven Central' in messages.getvalue()
            except (SystemExit, urllib.error.HTTPError):
                assert status in (204, 500) or tag != 'v' + version
                assert not output.exists()
print('Central check: existing, absent, server error and mismatched tag passed')
`], { encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
});
