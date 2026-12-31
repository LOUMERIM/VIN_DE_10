//! Builds the decompressing half of libdeflate 1.27 (Eric Biggers, MIT) from
//! `third-party/libdeflate-1.27`. Which of its fast paths runs is chosen by
//! the processor it finds itself on, so no flag for one is needed here.

use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../third-party/libdeflate-1.27");
    println!("cargo:rerun-if-changed={}", root.display());
    let lib = root.join("lib");
    cc::Build::new()
        .include(&root)
        // (Its atomics, `stdatomic.h`, are C11.)
        .std("c11")
        .files(["utils.c", "x86/cpu_features.c", "deflate_decompress.c", "zlib_decompress.c", "adler32.c"].map(|f| lib.join(f)))
        .warnings(false)
        // (A debug build of it would be slower than what it takes the place of.)
        .opt_level(2)
        .compile("victory_deflate");
}
