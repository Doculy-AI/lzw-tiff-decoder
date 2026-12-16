## `@doculy-ai/lzw-tiff-decoder`

A WebAssembly LZW decoder for TIFF images, built from [`weezl`](https://github.com/image-rs/weezl),
a purely safe and dependency-free Rust crate. The module imports nothing from the host.

This is a fork of [`developmentseed/lzw-tiff-decoder`](https://github.com/developmentseed/lzw-tiff-decoder)
(itself a fork of [`manzt/lzw-tiff-decoder`](https://github.com/manzt/lzw-tiff-decoder)). It adds:

- a fix for a decode loop that never returned on a truncated, empty or invalid block; it now throws;
- a CommonJS entry, and synchronous instantiation in both entries (no top-level await);
- a committed `Cargo.lock` and a build in a digest-pinned Rust image, with the module's sha256 recorded.

## Installation

```bash
yarn add @doculy-ai/lzw-tiff-decoder
```

The package is published to GitHub Packages, so the `@doculy-ai` scope must point at
`https://npm.pkg.github.com`.

## Usage

```javascript
import { decompress } from '@doculy-ai/lzw-tiff-decoder';
// or: const { decompress } = require('@doculy-ai/lzw-tiff-decoder');

const compressedBytes = new Uint8Array(/* tile or strip from tiff */);
const maxUncompressedSize = tileWidth * tileHeight * bitsPerSample / 8;

const decoded = decompress(compressedBytes, maxUncompressedSize);
```

`decompress` stops at the end code or once `maxUncompressedSize` bytes are written, and throws
`Failed to decode with LZW decoder.` when the block is truncated, empty or holds an invalid code.

## Development

Building needs Docker: the module is compiled in a digest-pinned `rust:*-slim` image
(see `scripts/in-rust-image.sh`).

```bash
yarn build   # compiles the module, prints its sha256 to dist/index_bg.wasm.sha256
yarn test    # cargo test, then a smoke test of both entries
```

Releases are published by CI when a pull request merges into `main`; the version comes from the
pull request title (conventional commits). Do not publish by hand.
