// Packs wasm/js with npm pack, installs the tarball into a temporary folder, and loads @ricemath/sky from there.
// Usage: node --test wasm/tests/package.mjs (runs wasm/build-npm.sh first when wasm/js/sky.wasm is missing).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, writeFileSync, mkdirSync, rmSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const target = process.env.CARGO_TARGET_DIR ?? join(root, 'target');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));

/** Bits of one f64 as 16 hex digits. */
const bitsOf = value => {
  const f = new Float64Array([value]);
  return new BigUint64Array(f.buffer)[0].toString(16).padStart(16, '0');
};
/** f64 values from comma-joined hex bits. */
const fromHex = text => text.split(',').map(h => {
  const u = new BigUint64Array([BigInt('0x' + h)]);
  return new Float64Array(u.buffer)[0];
});

/** The recorded results of the fixture rows (made by the native example, as the gate does). */
function recordedResults() {
  const file = join(target, 'wasm/fixture_results.tsv');
  if (existsSync(file)) return readFileSync(file, 'utf8');
  return execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-sky-wasm', '--example', 'fixture_results'],
    { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28, timeout: 50000 });
}

test('npm package @ricemath/sky: pack, install, load() with no argument and load(bytes)', { timeout: 60000 }, async () => {
  const start = performance.now();
  if (!existsSync(join(js, 'sky.wasm'))) execFileSync('bash', [join(root, 'wasm/build-npm.sh')], { stdio: 'inherit', timeout: 55000 });
  for (const name of ['sky.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(js, name)), `build-npm.sh output missing: wasm/js/${name}`);
  }
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, /^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1], 'package.json version equals Cargo.toml version');
  assert.ok(!('private' in pkg), 'package.json has no private key');
  const repoUrl = /^repository\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repoUrl, 'Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, 'git+' + repoUrl + '.git', 'package.json repository.url is "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json repository.directory is wasm/js');
  assert.ok(typeof pkg.homepage === 'string' && pkg.homepage.startsWith(repoUrl), 'package.json homepage starts with the Cargo.toml repository');
  assert.ok(typeof pkg.bugs?.url === 'string' && pkg.bugs.url.startsWith(repoUrl), 'package.json bugs.url starts with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json keywords is a non-empty list');

  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-sky-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
      { cwd: js, encoding: 'utf8', timeout: 30000 }));
    const files = packed[0].files.map(f => f.path).sort();
    console.log(`npm pack file list: ${files.join(' ')}`);
    assert.ok(files.includes('sky.wasm'), 'tarball lists sky.wasm');
    const allowed = new Set([...pkg.files, 'package.json']);
    const outside = files.filter(f => !allowed.has(f));
    assert.deepEqual(outside, [], 'tarball has no file outside the files list');
    assert.deepEqual([...allowed].filter(f => !files.includes(f)), [], 'tarball has every file of the files list');

    const tarball = join(tmp, packed[0].filename);
    const tarText = execFileSync('tar', ['-xzOf', tarball], { timeout: 10000, maxBuffer: 1 << 28 });
    assert.ok(!tarText.includes('ricemath-sky-rust'), 'no file of the packed tarball contains the text "ricemath-sky-rust"');
    const app = join(tmp, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"sky-package-test","private":true,"type":"module"}\n');
    try {
      execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball],
        { cwd: app, stdio: 'pipe', timeout: 30000 });
    } catch {
      const dest = join(app, 'node_modules/@ricemath/sky');
      mkdirSync(dest, { recursive: true });
      execFileSync('tar', ['-xzf', tarball, '-C', dest, '--strip-components=1'], { timeout: 10000 });
    }
    // Resolve @ricemath/sky as a consumer in the temporary folder does.
    writeFileSync(join(app, 'probe.mjs'), "export * from '@ricemath/sky';\n");
    const { load } = await import(pathToFileURL(join(app, 'probe.mjs')).href);
    const installedDir = resolve(app, 'node_modules/@ricemath/sky');

    const sky = await load();
    assert.equal(sky.version, pkg.version);

    const line = recordedResults().split('\n').map(l => l.split('\t'))
      .find(cols => cols[0] === 'R' && cols[1] === 'julian_day' && cols[4] === '0');
    assert.ok(line, 'a recorded julian_day row with code 0');
    const args = fromHex(line[3]);
    const expected = line[5].split(',');
    assert.deepEqual(Array.from(sky.call('julian_day', args), bitsOf), expected, 'load() result has the recorded bits');

    const fromBytes = await load(await readFile(join(installedDir, 'sky.wasm')));
    assert.deepEqual(Array.from(fromBytes.call('julian_day', args), bitsOf), expected, 'load(bytes) result has the recorded bits');
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
  const elapsed = performance.now() - start;
  assert.ok(elapsed < 60000, `package test took ${Math.round(elapsed)} ms`);
});
