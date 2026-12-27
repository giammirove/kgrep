//! Says what's wrong on a processor kgrep can't run on, where it would crash otherwise. The whole
//! program is compiled for x86-64-v3, so this runs before anything else and stays simple.
use std::arch::x86_64::{__cpuid, __cpuid_count};

/// Whether the processor and the system support AVX2 and the rest of x86-64-v3, from the
/// answers of the `cpuid` instruction. Rust's own check is always true in a program compiled for AVX2.
fn supported(leaf1_ecx: u32, leaf7_ebx: u32, ext1_ecx: u32) -> bool {
    let has = |bits: u32, wanted: &[u32]| wanted.iter().all(|b| bits >> b & 1 == 1);
    // FMA, MOVBE, saved by the system, AVX, F16C; BMI1, AVX2, BMI2; LZCNT
    has(leaf1_ecx, &[12, 22, 27, 28, 29]) && has(leaf7_ebx, &[3, 5, 8]) && has(ext1_ecx, &[5])
}

#[inline(never)]
pub fn check() {
    let (max, ext) = (__cpuid(0).eax, __cpuid(0x8000_0000).eax);
    let leaf7 = if max >= 7 { __cpuid_count(7, 0).ebx } else { 0 };
    let ext1 = if ext >= 0x8000_0001 { __cpuid(0x8000_0001).ecx } else { 0 };
    if !supported(__cpuid(1).ecx, leaf7, ext1) {
        let text = b"kgrep: this processor has no AVX2, which kgrep needs\n";
        unsafe { libc_write(2, text.as_ptr(), text.len()) };
        std::process::exit(2);
    }
}

unsafe extern "C" {
    #[link_name = "write"]
    fn libc_write(fd: i32, text: *const u8, len: usize) -> isize;
}

#[test]
fn only_with_avx2() {
    let (a, b, c) = (1 << 12 | 1 << 22 | 1 << 27 | 1 << 28 | 1 << 29, 1 << 3 | 1 << 5 | 1 << 8, 1 << 5);
    assert!(supported(a, b, c));
    assert!(!supported(a, b & !(1 << 5), c));
    assert!(!supported(a & !(1 << 27), b, c));
    assert!(!supported(0, 0, 0));
}
