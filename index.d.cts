/**
 * Decodes one TIFF LZW block (MSB first, with the TIFF early code size switch)
 * into at most `max_uncompressed_size` bytes. Throws on a truncated, empty or
 * invalid block.
 */
export declare function decompress(src: Uint8Array, max_uncompressed_size: number): Uint8Array;
