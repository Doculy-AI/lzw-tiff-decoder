'use strict';
// Smoke test of the CommonJS entry, on the main thread and in a worker thread.
// Each case runs in a worker with a timeout, so a decoder that loops forever fails the test instead of hanging it.
const assert = require('node:assert');
const { Worker, isMainThread, parentPort, workerData } = require('node:worker_threads');
const cases = require('./cases.json');

function run(bytes) {
  const { decompress } = require('@doculy-ai/lzw-tiff-decoder');
  try {
    return { length: decompress(new Uint8Array(bytes), cases.max).length };
  } catch (e) {
    return { error: e.message };
  }
}

if (!isMainThread) {
  parentPort.postMessage(run(workerData));
} else {
  const inWorker = (bytes) =>
    new Promise((resolve, reject) => {
      const w = new Worker(__filename, { workerData: bytes });
      const timer = setTimeout(() => w.terminate().then(() => reject(new Error('timed out'))), 5000);
      w.once('message', (m) => { clearTimeout(timer); w.terminate().then(() => resolve(m)); });
      w.once('error', reject);
    });
  (async () => {
    assert.deepStrictEqual(run(cases.valid.withEnd), { length: 1 });
    assert.deepStrictEqual(await inWorker(cases.valid.withEnd), { length: 1 });
    for (const [name, bytes] of Object.entries(cases.invalid)) {
      assert.deepStrictEqual(await inWorker(bytes), { error: 'Failed to decode with LZW decoder.' }, name);
    }
    console.log('CommonJS entry: ok');
  })().catch((e) => { console.error(e); process.exit(1); });
}
