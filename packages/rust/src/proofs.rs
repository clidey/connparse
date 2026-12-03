//! Kani proof harness: `starts_ci`, which slices by byte index, never panics
//! for any text built from a few chosen pieces. Run it with `cargo kani` in
//! this package (needs `cargo install kani-verifier` and `cargo kani setup`);
//! it takes a few seconds. It is compiled only by Kani.
//!
//! Keep proofs here this small. The helpers that allocate (`safe_decode`,
//! `parse_host_port`) ran past a minute and several gigabytes of memory even
//! on texts of three pieces; `tests/property_test.rs` covers those.

use super::*;

/// The pieces a text is built from: the characters the helpers treat
/// specially, a letter, a digit, and one character that takes two bytes.
const PIECES: [&str; 6] = ["%", "a", "1", ":", "[", "é"];

/// Every text of at most `pieces` pieces, written into `buffer`.
fn any_text(buffer: &mut [u8; 6], pieces: u8) -> &str {
    let mut length = 0;
    let count: u8 = kani::any();
    kani::assume(count <= pieces);
    for _ in 0..count {
        let pick: usize = kani::any();
        kani::assume(pick < PIECES.len());
        let piece = PIECES[pick].as_bytes();
        buffer[length..length + piece.len()].copy_from_slice(piece);
        length += piece.len();
    }
    std::str::from_utf8(&buffer[..length]).unwrap()
}

#[kani::proof]
#[kani::unwind(8)]
fn starts_ci_never_panics() {
    let (mut value, mut prefix) = ([0; 6], [0; 6]);
    let _ = starts_ci(any_text(&mut value, 3), any_text(&mut prefix, 2));
}
