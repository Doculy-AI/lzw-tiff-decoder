// Smoke test of the ES module entry. Each case runs in a worker with a timeout,
// so a decoder that loops forever fails the test instead of hanging it.
import assert from 'node:assert';
import { readFileSync } from 'node:fs';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { decompress } from '@doculy-ai/lzw-tiff-decoder';

const cases = JSON.parse(readFileSync(new URL('./cases.json', import.meta.url), 'utf8'));

function run(bytes) {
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
      const w = new Worker(new URL(import.meta.url), { workerData: bytes });
      const timer = setTimeout(() => w.terminate().then(() => reject(new Error('timed out'))), 5000);
      w.once('message', (m) => { clearTimeout(timer); w.terminate().then(() => resolve(m)); });
      w.once('error', reject);
    });
  assert.deepStrictEqual(run(cases.valid.withEnd), { length: 1 });
  for (const [name, bytes] of Object.entries(cases.invalid)) {
    assert.deepStrictEqual(await inWorker(bytes), { error: 'Failed to decode with LZW decoder.' }, name);
  }
  console.log('ES module entry: ok');
}
