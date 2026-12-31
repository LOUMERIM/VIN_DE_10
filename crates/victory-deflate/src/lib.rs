//! libdeflate's decompression of a zlib stream that is all there at once
//! (libdeflate 1.27, Eric Biggers, MIT; `third-party/libdeflate-1.27`, its
//! decompressing half, every file as published).
//!
//! After VODKA's `larp-deflate` (skuza, from Bandaid's CPU pack, 682324b983,
//! GPL-3.0-or-later), by way of VODKA Continued.

use std::ffi::c_void;
use std::ptr::NonNull;

unsafe extern "C" {
    fn libdeflate_alloc_decompressor() -> *mut c_void;
    fn libdeflate_free_decompressor(decompressor: *mut c_void);
    fn libdeflate_zlib_decompress_ex(
        decompressor: *mut c_void,
        input: *const c_void,
        input_size: usize,
        output: *mut c_void,
        output_room: usize,
        input_used: *mut usize,
        output_written: *mut usize,
    ) -> i32;
}

/// Why a stream was refused (`enum libdeflate_result`): 1 its data are bad,
/// 3 there is no room for what it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused(pub i32);

/// The tables one stream after the other is decoded with. One thread's.
pub struct Decompressor(NonNull<c_void>);

impl Decompressor {
    /// None when memory is out.
    pub fn new() -> Option<Decompressor> {
        // SAFETY: takes nothing; null when it found no memory.
        NonNull::new(unsafe { libdeflate_alloc_decompressor() }).map(Decompressor)
    }

    /// Unpacks the zlib stream at the start of `input` into `out`, and gives
    /// the bytes written: fewer than `out` holds if the stream is shorter. Its
    /// checksum is checked; what lies behind it in `input` is left alone.
    pub fn zlib(&mut self, input: &[u8], out: &mut [u8]) -> Result<usize, Refused> {
        let (mut used, mut written) = (0, 0);
        // SAFETY: a live decompressor, used by one caller at a time (`&mut`);
        // both buffers are as long as said, and only `out` is written.
        let result = unsafe {
            libdeflate_zlib_decompress_ex(
                self.0.as_ptr(),
                input.as_ptr().cast(),
                input.len(),
                out.as_mut_ptr().cast(),
                out.len(),
                &mut used,
                &mut written,
            )
        };
        if result == 0 { Ok(written) } else { Err(Refused(result)) }
    }
}

impl Drop for Decompressor {
    fn drop(&mut self) {
        // SAFETY: made by `new`, and gone after this.
        unsafe { libdeflate_free_decompressor(self.0.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "hello hello hello hello", packed with `zlib`.
    const PACKED: [u8; 16] =
        [0x78, 0xda, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x27, 0x01, 0x68, 0x03, 0x08, 0xb1];
    const PLAIN: &[u8] = b"hello hello hello hello";

    #[test]
    fn a_stream_is_unpacked_or_refused_and_nothing_else_is_written() {
        let mut d = Decompressor::new().unwrap();
        let behind: Vec<u8> = PACKED.iter().copied().chain([7; 9]).collect();
        let mut checksum = PACKED;
        checksum[15] ^= 1;
        let mut head = PACKED;
        head[1] ^= 1;
        let n = PLAIN.len();
        for (input, room, expected) in [
            (&PACKED[..], n, Ok(n)),
            (&PACKED[..], 64, Ok(n)),
            (&behind[..], 64, Ok(n)),
            (&PACKED[..15], 64, Err(Refused(1))),
            (&PACKED[..], n - 1, Err(Refused(3))),
            (&checksum[..], 64, Err(Refused(1))),
            (&head[..], 64, Err(Refused(1))),
            (&[][..], 64, Err(Refused(1))),
        ] {
            let mut out = vec![0xa5; room + 8];
            assert_eq!(d.zlib(input, &mut out[..room]), expected, "{} bytes into {room}", input.len());
            assert!(out[room..].iter().all(|&b| b == 0xa5), "nothing behind the room is written");
            if let Ok(n) = expected {
                assert_eq!(&out[..n], PLAIN);
            }
        }
    }
}
