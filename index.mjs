import { initSync, decompress as wasmDecompress } from './dist/web/index.js';
import { wasmBytes } from './dist/wasm-bytes.mjs';

// The module is small, so it is compiled synchronously: no top-level await.
initSync({ module: wasmBytes });

export function decompress(src, max_uncompressed_size) {
  const decoded = wasmDecompress(src, max_uncompressed_size);
  if (decoded.length === 0) {
    throw Error('Failed to decode with LZW decoder.');
  }
  return decoded;
}
