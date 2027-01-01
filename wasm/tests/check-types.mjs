// Checks that sky.js, sky.d.ts and package.json agree. Usage: node check-types.mjs <module.wasm>
import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { load } from '../js/sky.js';
import { checkF64 } from './f64-wrapper.mjs';

const fail = msg => { console.error(`types check FAILED: ${msg}`); process.exit(1); };
const skyUrl = new URL('../js/sky.js', import.meta.url);
const js = await readFile(skyUrl, 'utf8');
const dts = await readFile(new URL('../js/sky.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));

if (/^export\s*\{/m.test(js) || /^export\s+default/m.test(js)) fail('sky.js uses `export {` or `export default`');
const exportsJs = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(m => m[1]);
const actual = Object.keys(await import(skyUrl.href));
if (JSON.stringify([...exportsJs].sort()) !== JSON.stringify([...actual].sort())) {
  fail(`sky.js export lines [${exportsJs}] differ from module keys [${actual}]`);
}

const decls = [...dts.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)]
  .map(m => ({ kind: m[1], name: m[2] }));
const valueDecls = decls.filter(d => ['function', 'const', 'let', 'class'].includes(d.kind)).map(d => d.name);
for (const n of exportsJs) if (!valueDecls.includes(n)) fail(`value export ${n} has no declaration in sky.d.ts`);
for (const n of valueDecls) if (!exportsJs.includes(n)) fail(`declaration ${n} in sky.d.ts is not an export of sky.js`);

const block = /^export\s+interface\s+Sky\s*\{([\s\S]*?)^\}/m.exec(dts);
if (!block) fail('no `export interface Sky` in sky.d.ts');
const formsDts = await readFile(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
const formsBlock = /^export\s+interface\s+SkyNumberForms\s*\{([\s\S]*?)^\}/m.exec(formsDts);
if (!formsBlock) fail('no `export interface SkyNumberForms` in number-forms.d.ts');
const declared = [...block[1].matchAll(/^\s{2}([A-Za-z_$][\w$]*)\s*[(:?]/gm), ...formsBlock[1].matchAll(/^\s{2}([A-Za-z_$][\w$]*)\s*[(:?]/gm)].map(m => m[1]);
const wasmPath = process.argv[2];
if (!wasmPath) fail('missing module path argument');
const m = await load(await readFile(wasmPath));
const members = Object.keys(m);
const missing = members.filter(k => !declared.includes(k));
const extra = declared.filter(k => !members.includes(k));
if (missing.length || extra.length) fail(`Sky members differ: not declared [${missing}], not in module [${extra}]`);

if ('private' in pkg) fail('package.json: private must be absent (published as @ricemath/sky)');
if (pkg.name !== '@ricemath/sky') fail('package.json: name must be @ricemath/sky');
if (pkg.type !== 'module') fail('package.json: type must be module');
if ('dependencies' in pkg) fail('package.json: dependencies are not allowed');

console.log(`types check: ${exportsJs.length} exports, ${valueDecls.length} declarations, ${members.length} members match`);

await checkF64(m);
