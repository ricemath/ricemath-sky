// Checks the npm page wasm/js/README.md and runs its first Node example on the packed package.
// Usage: node --test wasm/tests/readme.mjs (builds the module with wasm/build-npm.sh first).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const readme = readFileSync(join(js, 'README.md'), 'utf8');

const SECTIONS = ['# @ricemath/sky', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** Level 1 and 2 headings outside code blocks, in page order. */
function headings(text) {
  return text.replace(/^```[\s\S]*?^```$/gm, '').split('\n').filter(line => /^##? /.test(line));
}

/** Inline links, reference definitions, HTML attributes, autolinks and bare URLs. */
const LINK = /\]\(\s*([^)\s]*)|^\s*\[[^\]]+\]:\s*(\S+)|(?:href|src)="([^"]*)"|<([a-z][a-z0-9+.-]*:[^>\s]*)>|\b([a-z][a-z0-9+.-]*:\/\/[^\s)>"]*)/gi;

/** One message for each line with a link that is not https:// or with the old repository name. */
function linkProblems(text) {
  const problems = [];
  text.split('\n').forEach((line, index) => {
    const where = `line ${index + 1}: ${line}`;
    if (line.includes('ricemath-sky-rust')) problems.push(`old repository name, ${where}`);
    const targets = [...line.matchAll(LINK)].map(match => match.slice(1).find(group => group !== undefined) ?? '');
    if (targets.some(target => !target.startsWith('https://'))) problems.push(`link without https://, ${where}`);
  });
  return problems;
}

test('README sections are in the order of the npm page', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('README links are absolute https links and name no old repository', () => {
  assert.deepEqual(linkProblems(readme), []);
});

test('the link check fails on a bad line and names it', () => {
  const old = 'See https://github.com/ricemath/ricemath-sky-rust';
  assert.deepEqual(linkProblems(`ok\n${old}`), [`old repository name, line 2: ${old}`]);
  for (const line of ['[a](docs/wasm.md)', '[a]: ../x.md', '<a href="x.md">', 'http://example.org']) {
    assert.deepEqual(linkProblems(line), [`link without https://, line 1: ${line}`]);
  }
});

test('the first Node example runs on the built package and prints the commented output', { timeout: 60000 }, () => {
  const section = readme.split('\n## Example (Node)\n')[1]?.split('\n## ')[0] ?? '';
  const code = /^```js\n([\s\S]*?)^```$/m.exec(section)?.[1];
  assert.ok(code, '## Example (Node) has a js code block');
  const expected = [...code.matchAll(/\/\/ prints: (.*)$/gm)].map(match => match[1]);
  assert.ok(expected.length > 0, 'the example states its output');
  assert.equal(expected.length, code.match(/console\.log\(/g)?.length, 'each console.log states its output');

  execFileSync('bash', [join(root, 'wasm/build-npm.sh')], { stdio: 'pipe', timeout: 55000 });
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-sky-readme-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
      { cwd: js, encoding: 'utf8', timeout: 30000 }));
    const installed = join(tmp, 'node_modules/@ricemath/sky');
    mkdirSync(installed, { recursive: true });
    execFileSync('tar', ['-xzf', join(tmp, packed[0].filename), '-C', installed, '--strip-components=1'], { timeout: 10000 });
    writeFileSync(join(tmp, 'example.mjs'), code);
    const output = execFileSync(process.execPath, ['example.mjs'], { cwd: tmp, encoding: 'utf8', timeout: 10000 });
    assert.deepEqual(output.trimEnd().split('\n'), expected);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
