# @ricemath/sky

JavaScript wrapper of the ricemath-sky WebAssembly module: positions of the Sun and the Moon, time
scales, coordinate frames, rise, transit and set. The package holds the module (`sky.wasm`); the wrapper
computes nothing itself.

## Install

```sh
npm install @ricemath/sky
```

## Use from Node (22 or later)

```js
import { load } from '@ricemath/sky';

// With no argument, load() reads the sky.wasm file of the package.
const sky = await load();
const jd = sky.julianDay(2024, 6, 21);
console.log(jd);
// load(bytes) still accepts the bytes or a compiled WebAssembly.Module.
console.log(sky.version);
```

In a browser, `load()` fetches `sky.wasm` next to `sky.js`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-sky-rust/blob/main/docs/wasm.md) for the
functions, the units, the errors and the tests.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
