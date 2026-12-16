use wasm_bindgen::prelude::*;
use weezl::decode::Decoder;
use weezl::{BitOrder, LzwStatus};

#[cfg(all(feature = "lol_alloc", target_arch = "wasm32"))]
#[global_allocator]
static ALLOCATOR: lol_alloc::LockedAllocator<lol_alloc::FreeListAllocator> =
    lol_alloc::LockedAllocator::new(lol_alloc::FreeListAllocator::new());

/// Call this function at least once during initialization to get better error
// messages if the underlying Rust code ever panics (creates uncaught errors).
#[cfg(feature = "debug")]
#[wasm_bindgen(js_name = setPanicHook)]
pub fn set_panic_hook() {
    // When the `console_error_panic_hook` feature is enabled, we can call the
    // `set_panic_hook` function at least once during initialization, and then
    // we will get better error messages if our code ever panics.
    //
    // For more details see
    // https://github.com/rustwasm/console_error_panic_hook#readme
    console_error_panic_hook::set_once();
}

/// Why a block failed to decode.
#[derive(Debug, PartialEq, Eq)]
enum DecodeError {
    /// The stream holds a code that is not in the table.
    InvalidCode,
    /// The input ran out before the output was full and before an end code.
    MissingEndCode,
}

/// Decodes one TIFF LZW block into at most `max_uncompressed_length` bytes.
///
/// Stops at the end code or once the output is full, whichever comes first.
/// Fails on an invalid code, and when the input runs out first: without
/// that check the loop below never ends, since weezl reports `NoProgress`
/// without consuming anything once the input is exhausted.
// Adapted from: https://github.com/image-rs/image-tiff/blob/4900c8287193158e0c9b391b0586a5aa4be23ba3/src/decoder/stream.rs#L301-L353
fn decode(compressed: &[u8], max_uncompressed_length: usize) -> Result<Vec<u8>, DecodeError> {
    let mut decoder = Decoder::with_tiff_size_switch(BitOrder::Msb, 8);
    let mut uncompressed = Vec::with_capacity(max_uncompressed_length);
    let mut bytes_read = 0;

    while uncompressed.len() < max_uncompressed_length {
        let bytes_written = uncompressed.len();

        // Resize vector only if needed
        uncompressed.reserve(1 << 12);
        let buffer_space = uncompressed.capacity().min(max_uncompressed_length);
        // Initialize unwritten bytes with zeros
        uncompressed.resize(buffer_space, 0u8);

        // Decode unread portion into unwritten
        let result = decoder.decode_bytes(
            &compressed[bytes_read..],
            &mut uncompressed[bytes_written..],
        );

        bytes_read += result.consumed_in;
        uncompressed.truncate(bytes_written + result.consumed_out);

        match result.status {
            Ok(LzwStatus::Ok) => {}
            Ok(LzwStatus::Done) => break,
            // The output always has room here, so no progress means the input
            // is exhausted and no end code was found.
            Ok(LzwStatus::NoProgress) => return Err(DecodeError::MissingEndCode),
            Err(_) => return Err(DecodeError::InvalidCode),
        }
    }

    Ok(uncompressed)
}

/// Decodes one TIFF LZW block. Returns an empty array when the block is
/// invalid or truncated; the JavaScript wrapper turns that into an error.
#[wasm_bindgen]
pub fn decompress(compressed: &[u8], max_uncompressed_length: usize) -> Vec<u8> {
    decode(compressed, max_uncompressed_length).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{decode, decompress, DecodeError};
    use weezl::encode::Encoder;
    use weezl::BitOrder;

    fn sample(len: usize) -> Vec<u8> {
        (0..len).map(|i| ((i * 7 % 251) ^ (i >> 8)) as u8).collect()
    }

    fn encode(data: &[u8]) -> Vec<u8> {
        Encoder::with_tiff_size_switch(BitOrder::Msb, 8)
            .encode(data)
            .unwrap()
    }

    #[test]
    fn decodes_a_complete_block() {
        let data = sample(65536);
        assert_eq!(decode(&encode(&data), data.len()), Ok(data));
    }

    #[test]
    fn stops_at_the_end_code_before_the_output_is_full() {
        let data = sample(100);
        assert_eq!(decode(&encode(&data), 1000), Ok(data));
    }

    #[test]
    fn fails_on_a_truncated_block_instead_of_looping_forever() {
        let data = sample(65536);
        let compressed = encode(&data);
        for cut in [compressed.len() / 2, compressed.len() * 9 / 10] {
            assert_eq!(
                decode(&compressed[..cut], data.len()),
                Err(DecodeError::MissingEndCode)
            );
        }
    }

    #[test]
    fn fails_on_empty_input() {
        assert_eq!(decode(&[], 65536), Err(DecodeError::MissingEndCode));
    }

    #[test]
    fn fails_on_an_invalid_code() {
        // A first 9-bit code of 511, beyond the 258 entries a fresh table holds.
        assert_eq!(decode(&[0xff, 0x80], 65536), Err(DecodeError::InvalidCode));
    }

    #[test]
    fn decompress_returns_empty_on_failure() {
        assert!(decompress(&[], 65536).is_empty());
    }
}
