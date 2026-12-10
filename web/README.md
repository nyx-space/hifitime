# hifitime for JavaScript and TypeScript

WebAssembly bindings for [hifitime](https://github.com/nyx-space/hifitime), with
TypeScript declarations. Every method calls the hifitime Rust crate, so the
results match the Rust crate and the Python package.

```bash
npm install hifitime
```

```ts
import { Duration, Epoch, TimeScale } from 'hifitime';

const launch = new Epoch('2024-02-29T12:34:56.789 UTC');
launch.toGregorianString(TimeScale.GPST); // 2024-02-29T12:35:14.789000000 GPST
launch.add(Duration.fromHours(1.5)).durationSince(launch).toString(); // 1 h 30 min
```

The package holds the WebAssembly binary inline and loads it on import. It needs
no init call and no bundler plugin. It works in Node 18 and later, in a browser,
and with Angular, Vite, and webpack.

## Notes

* **Precision.** A JavaScript `number` holds 53 significant bits, so a method that
  returns a `number` can lose nanoseconds. Exact values are a `bigint`, for
  example `Duration.totalNanoseconds()` and `Epoch.toUnixNanoseconds()`.
  Arithmetic between epochs and durations is always exact.
* **Errors.** A method that fails throws an `Error` with the hifitime message.
* **Memory.** Each object owns WebAssembly memory. The garbage collector releases
  it. Call `free()` to release it earlier, for example in a loop.
* **Bundle size.** The inline binary adds about 110 kB with gzip. In Angular,
  this can exceed the default warning budget of 500 kB. Use the `hifitime/web`
  entry point below, use a dynamic `import('hifitime')`, or raise the budget in
  `angular.json`.
* **Absent features.** The `ut1` and `lts` features download files, so the
  package omits them. The IERS leap seconds are built in.

## Loading the binary as its own file

`hifitime/web` exports the same API, but leaves the binary in its own file,
`hifitime_bg.wasm`, and loads it when you call `init()`. With gzip, the download
is about 23% smaller than the inline entry point. The browser compiles the binary
while it downloads, rather than decoding and compiling it at import, and caches it
apart from your JavaScript.

```ts
import init, { Epoch, TimeScale } from 'hifitime/web';

await init(); // once, before the first call
new Epoch('2024-02-29T12:34:56.789 UTC').toGregorianString(TimeScale.GPST);
```

With no argument, `init()` fetches `hifitime_bg.wasm` from beside the JavaScript
file, through `new URL('hifitime_bg.wasm', import.meta.url)`. Vite and webpack 5
see that URL and emit the binary as an asset. Elsewhere, pass its URL or its
bytes: `init({ module_or_path: url })`. In Node, read the file and use
`initSync({ module: bytes })`.

## Build and test

Run these commands in `web/`. They need `wasm-pack`, the `wasm32-unknown-unknown`
target, and Node 18 or later.

```bash
npm run build   # writes the npm package into pkg-inline/
npm test        # builds, then runs the JavaScript and the Rust tests
```

## Release

The npm version is the version in the root `Cargo.toml`. A tag runs
`.github/workflows/wasm.yml`, which publishes `pkg-inline/` to npm. The workflow
needs an npm automation token in the repository secret `NPM_TOKEN`.
