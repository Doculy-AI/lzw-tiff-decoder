'use strict';

// wasm-bindgen's Node.js glue reads and instantiates the module synchronously on
// first require, so this entry works in CommonJS code and in worker threads.
const { decompress: wasmDecompress } = require('./dist/node/index.cjs');

function decompress(src, max_uncompressed_size) {
  const decoded = wasmDecompress(src, max_uncompressed_size);
  if (decoded.length === 0) {
    throw Error('Failed to decode with LZW decoder.');
  }
  return decoded;
}

exports.decompress = decompress;
