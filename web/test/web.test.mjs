// Tests the `hifitime/web` entry point, which loads the binary from its own file.

import assert from 'node:assert/strict';
import { readFileSync, statSync } from 'node:fs';
import { describe, test } from 'node:test';

import init, { Epoch, TimeScale, version } from '../pkg-inline/hifitime.js';

const pkg = new URL('../pkg-inline/', import.meta.url);
const manifest = JSON.parse(readFileSync(new URL('package.json', pkg), 'utf8'));

describe('hifitime/web', () => {
  test('ships every file its exports name', () => {
    for (const [subpath, target] of Object.entries(manifest.exports)) {
      const paths = typeof target === 'string' ? [target] : Object.values(target);
      for (const path of paths) {
        assert.ok(statSync(new URL(path, pkg)).isFile(), `${subpath} names ${path}`);
        assert.ok(manifest.files.includes(path.replace('./', '')), `${path} is in files`);
      }
    }
  });

  test('loads the binary with init', async () => {
    // Node's fetch cannot read a file: URL, so the test passes the bytes.
    await init({ module_or_path: readFileSync(new URL('hifitime_bg.wasm', pkg)) });
    assert.match(version(), /^\d+\.\d+\.\d+/);
    const epoch = new Epoch('2024-02-29T12:34:56.789 UTC');
    assert.equal(epoch.toGregorianString(TimeScale.GPST), '2024-02-29T12:35:14.789000000 GPST');
  });
});
