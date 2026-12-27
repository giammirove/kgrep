//! Runtime shim: the parts of Blood's `std` the generated code calls.
use std::arch::x86_64::*;
use std::ops::{BitAnd, BitOr, BitXor, Not};
pub trait Wr: Copy { fn a(self, o: Self) -> Self; fn s(self, o: Self) -> Self; fn m(self, o: Self) -> Self; fn l(self, o: Self) -> Self; fn r(self, o: Self) -> Self; }
macro_rules! wr { ($($t:ty)*) => { $(impl Wr for $t {
    #[inline(always)] fn a(self, o: Self) -> Self { self.wrapping_add(o) }
    #[inline(always)] fn s(self, o: Self) -> Self { self.wrapping_sub(o) }
    #[inline(always)] fn m(self, o: Self) -> Self { self.wrapping_mul(o) }
    #[inline(always)] fn l(self, o: Self) -> Self { self.wrapping_shl(o as u32) }
    #[inline(always)] fn r(self, o: Self) -> Self { self.wrapping_shr(o as u32) }
})* } }
wr!(u8 u16 u32 u64 i8 i16 i32 i64);
#[inline(always)] pub fn wadd<T: Wr>(a: T, b: T) -> T { a.a(b) }
#[inline(always)] pub fn wsub<T: Wr>(a: T, b: T) -> T { a.s(b) }
#[inline(always)] pub fn wmul<T: Wr>(a: T, b: T) -> T { a.m(b) }
#[inline(always)] pub fn wshl<T: Wr>(a: T, b: T) -> T { a.l(b) }
#[inline(always)] pub fn wshr<T: Wr>(a: T, b: T) -> T { a.r(b) }
#[inline(always)] pub fn clear_lowest(x: u64) -> u64 { x & x.wrapping_sub(1) }
#[inline(always)] pub fn ascii_lower(b: u8) -> u8 { b.to_ascii_lowercase() }
#[inline(always)] pub fn ascii_upper(b: u8) -> u8 { b.to_ascii_uppercase() }
macro_rules! ld { ($($n:ident $t:ty, $w:expr;)*) => { $(#[inline(always)] pub fn $n(d: &[u8], at: u64) -> $t { let a = at as usize; <$t>::from_le_bytes(d[a..a + $w].try_into().unwrap()) })* } }
ld! { load_u16_le u16, 2; load_u32_le u32, 4; load_u64_le u64, 8; }
/// First `c` in `d[from..to]`, or `to`.
#[inline] pub fn find_byte(d: &[u8], from: u64, to: u64, c: u8) -> u64 { d[from as usize..to as usize].iter().position(|&b| b == c).map_or(to, |i| from + i as u64) }
// Compiler intrinsics that Blood's own std is written on. Bounds are checked, as in Blood.
pub fn buf_new<T>() -> Vec<T> { Vec::new() }
/// Room for `n` items and 128 bytes more. Threads write these buffers all the time, and the system's allocator
/// may put two threads' buffers side by side. On one cache line, each write would stall the other thread.
pub fn buf_apart<T>(b: &mut Vec<T>, n: u64) { if b.capacity() == 0 { b.reserve_exact(n as usize + 128 / size_of::<T>() as usize) } }
pub fn buf_filled<T: Clone>(n: u64, x: T) -> Vec<T> { vec![x; n as usize] }
pub fn buf_len<T>(b: &Vec<T>) -> u64 { b.len() as u64 }
#[inline(always)] pub fn buf_get<T: Clone>(b: &Vec<T>, i: u64) -> T { b[i as usize].clone() }
#[inline(always)] pub fn buf_set<T>(b: &mut Vec<T>, i: u64, x: T) { b[i as usize] = x }
pub fn buf_swap<T>(b: &mut Vec<T>, i: u64, j: u64) { b.swap(i as usize, j as usize) }
#[inline(always)] pub fn buf_push<T>(b: &mut Vec<T>, x: T) { b.push(x) }
pub fn buf_pop<T>(b: &mut Vec<T>) -> T { b.pop().unwrap() }
pub fn str_byte(s: &str, i: u64) -> u8 { s.as_bytes()[i as usize] }
pub fn str_len(s: &str) -> u64 { s.len() as u64 }
/// Blood's `str`: static text and short text (Blood: 23 bytes, here 24) are never allocated or
/// copied; longer text is uniquely owned and copied by a clone.
pub type Str = compact_str::CompactString;
/// Text lent to a call that only reads it, as Blood's STR_CAP_BORROWED form: no copy, never freed.
/// The callee must not clone it.
pub fn lend(s: &str) -> Str { Str::const_new(unsafe { std::mem::transmute::<&str, &'static str>(s) }) }
pub trait Dup { fn dup(&self) -> Str; }
impl Dup for Str { #[inline] fn dup(&self) -> Str { self.clone() } }
impl Dup for str { #[inline] fn dup(&self) -> Str { Str::from(self) } }
pub fn str_push(s: &mut Str, x: &str) { s.push_str(x) }
pub fn str_concat(a: &str, b: &str) -> Str { let mut s = Str::with_capacity(a.len() + b.len()); s.push_str(a); s.push_str(b); s }
pub fn str_from_char(c: u32) -> Str { let mut s = Str::const_new(""); s.push(char::from_u32(c).unwrap_or('\u{FFFD}')); s }
/// Callers have validated the bytes already; this checks again rather than trusting them.
pub fn str_from_utf8_unchecked(b: &[u8]) -> Str { Str::from_utf8(b).unwrap() }
/// An index Blood's compiler has proved in bounds, so its code has no check here either. The
/// translator uses it only in functions where Blood's compiled code contains no bounds check.
#[derive(Clone, Copy)] pub struct U(pub u64);
impl<T> std::ops::Index<U> for [T] { type Output = T; #[inline(always)] fn index(&self, i: U) -> &T { debug_assert!((i.0 as usize) < self.len()); unsafe { self.get_unchecked(i.0 as usize) } } }
impl<T> std::ops::IndexMut<U> for [T] { #[inline(always)] fn index_mut(&mut self, i: U) -> &mut T { debug_assert!((i.0 as usize) < self.len()); unsafe { self.get_unchecked_mut(i.0 as usize) } } }
impl<T> std::ops::Index<U> for Vec<T> { type Output = T; #[inline(always)] fn index(&self, i: U) -> &T { &self[..][i] } }
impl<T> std::ops::IndexMut<U> for Vec<T> { #[inline(always)] fn index_mut(&mut self, i: U) -> &mut T { &mut self[..][i] } }
#[inline(always)] pub fn load_u64_le_u(d: &[u8], at: u64) -> u64 { debug_assert!(at as usize + 8 <= d.len()); unsafe { u64::from_le_bytes((d.as_ptr().add(at as usize) as *const [u8; 8]).read()) } }
pub struct Defer<F: FnMut()>(F);
impl<F: FnMut()> Drop for Defer<F> { fn drop(&mut self) { (self.0)() } }
pub fn defer<F: FnMut()>(f: F) -> Defer<F> { Defer(f) }
pub fn nofail<T, E>(r: Result<T, E>) -> T { match r { Ok(v) => v, Err(_) => unreachable!() } }
pub fn buf_truncate<T>(b: &mut Vec<T>, n: u64) { b.truncate(n as usize) }
/// Blood's compiler: on `u8` this sets the length to `cap`; on any other type it only reserves room.
pub fn buf_grow_u8<T>(b: &mut Vec<T>, used: u64, cap: u64) {
    b.truncate(used as usize);
    if used > 0 || std::any::type_name::<T>() != "u8" { b.reserve_exact((cap as usize).saturating_sub(b.len())); }
    if std::any::type_name::<T>() == "u8" {
        // SAFETY: T is u8, so the two Vec types are the same type.
        let b = unsafe { &mut *(b as *mut Vec<T> as *mut Vec<u8>) };
        // New memory from the system is zero already, and is not touched before it is used.
        if used == 0 && cap as usize > b.capacity() { *b = Vec::new(); *b = vec![0; cap as usize] } else { b.resize(cap as usize, 0) }
    }
}
/// Grows the length to cover a write past it (a bulk append), and never writes past capacity.
#[inline] pub fn buf_copy_from_slice<T: Copy>(b: &mut Vec<T>, at: u64, xs: &[T], from: u64, n: u64) {
    let (at, xs) = (at as usize, &xs[from as usize..][..n as usize]);
    if at + xs.len() <= b.len() { b[at..at + xs.len()].copy_from_slice(xs) } else {
        assert!(at <= b.len() && at + xs.len() <= b.capacity(), "bounds_check");
        b.truncate(at); b.extend_from_slice(xs)
    }
}
pub fn buf_copy_from_str(b: &mut Vec<u8>, at: u64, s: &str, from: u64, n: u64) { buf_copy_from_slice(b, at, s.as_bytes(), from, n) }
pub fn buf_copy_within<T: Copy>(b: &mut Vec<T>, at: u64, from: u64, n: u64) {
    let (at, from, n) = (at as usize, from as usize, n as usize);
    assert!(from + n <= b.len(), "bounds_check");
    if at + n > b.len() { assert!(at <= b.len() && at + n <= b.capacity(), "bounds_check"); if n > 0 { b.resize(at + n, b[0]) } }
    b.copy_within(from..from + n, at)
}
pub fn size_of<T>() -> u64 { std::mem::size_of::<T>() as u64 }
#[inline(always)] pub fn mul_hi(a: u64, b: u64) -> u64 { ((a as u128 * b as u128) >> 64) as u64 }
#[inline(always)] pub fn rotate_right(x: u64, n: u64) -> u64 { x.rotate_right((n & 63) as u32) }
macro_rules! vecs { ($V:ident $M:ident $R:ty, $n:literal, $set1:ident $loadu:ident $storeu:ident $blend:ident $eq:ident $mm:ident $and:ident $or:ident $xor:ident $add:ident $sub:ident $min:ident $max:ident $subs:ident $adds:ident $shuf:ident $align:ident $cast:ty, $full:expr) => {
    #[derive(Clone, Copy, Debug)] #[repr(transparent)] pub struct $V(pub $R);
    #[derive(Clone, Copy, Debug)] #[repr(transparent)] pub struct $M(pub $R);
    // SAFETY (all blocks): AVX2 is required at compile time; loads and stores are bounds-checked.
    impl $V {
        #[inline(always)] pub fn splat(b: u8) -> Self { unsafe { $V($set1(b as i8)) } }
        #[inline(always)] pub fn load(d: &[u8], at: u64) -> Self { let s = &d[at as usize..][..$n]; unsafe { $V($loadu(s.as_ptr() as *const $cast)) } }
        #[inline(always)] pub fn load_u(d: &[u8], at: u64) -> Self { debug_assert!(at as usize + $n <= d.len()); unsafe { $V($loadu(d.as_ptr().add(at as usize) as *const $cast)) } }
        #[inline(always)] pub fn store_u(self, d: &mut [u8], at: u64) { debug_assert!(at as usize + $n <= d.len()); unsafe { $storeu(d.as_mut_ptr().add(at as usize) as *mut $cast, self.0) } }
        #[inline(always)] pub fn store(self, d: &mut [u8], at: u64) { let s = &mut d[at as usize..][..$n]; unsafe { $storeu(s.as_mut_ptr() as *mut $cast, self.0) } }
        #[inline(always)] pub fn from_array(a: [u8; $n]) -> Self { Self::load(&a, 0) }
        #[inline(always)] pub fn to_array(self) -> [u8; $n] { unsafe { std::mem::transmute(self.0) } }
        #[inline(always)] pub fn select(m: $M, a: Self, b: Self) -> Self { unsafe { $V($blend(b.0, a.0, m.0)) } }
        #[inline(always)] pub fn veq(self, o: Self) -> $M { unsafe { $M($eq(self.0, o.0)) } }
        #[inline(always)] pub fn vne(self, o: Self) -> $M { !self.veq(o) }
        #[inline(always)] pub fn vle(self, o: Self) -> $M { self.min(o).veq(self) }
        #[inline(always)] pub fn vge(self, o: Self) -> $M { self.max(o).veq(self) }
        #[inline(always)] pub fn vlt(self, o: Self) -> $M { !self.vge(o) }
        #[inline(always)] pub fn vgt(self, o: Self) -> $M { !self.vle(o) }
        #[inline(always)] pub fn min(self, o: Self) -> Self { unsafe { $V($min(self.0, o.0)) } }
        #[inline(always)] pub fn max(self, o: Self) -> Self { unsafe { $V($max(self.0, o.0)) } }
        #[inline(always)] pub fn sat_sub(self, o: Self) -> Self { unsafe { $V($subs(self.0, o.0)) } }
        #[inline(always)] pub fn sat_add(self, o: Self) -> Self { unsafe { $V($adds(self.0, o.0)) } }
        /// Blood zeroes every index >= 16; pshufb only does so from 128, so push 16..=127 up first.
        #[inline(always)] pub fn swizzle(self, i: Self) -> Self { let i = i.sat_add(Self::splat(0x70)); unsafe { $V($shuf(self.0, i.0)) } }
        #[inline(always)] pub fn to_ascii_lower(self) -> Self { let up = self.vge(Self::splat(b'A')) & self.vle(Self::splat(b'Z')); self | $V(unsafe { $and(up.0, $set1(0x20)) }) }
    }
    impl $M {
        #[inline(always)] pub fn bitmask(self) -> u32 { unsafe { $mm(self.0) as u32 } }
        #[inline(always)] pub fn all(self) -> bool { self.bitmask() == $full }
        #[inline(always)] pub fn any(self) -> bool { self.bitmask() != 0 }
    }
    vecs!(@bits $V $and $or $xor $set1); vecs!(@bits $M $and $or $xor $set1);
    impl Wr for $V {
        #[inline(always)] fn a(self, o: Self) -> Self { unsafe { $V($add(self.0, o.0)) } }
        #[inline(always)] fn s(self, o: Self) -> Self { unsafe { $V($sub(self.0, o.0)) } }
        fn m(self, _: Self) -> Self { unimplemented!("vector multiply") } #[inline(always)] fn l(self, o: Self) -> Self { let k = o.lane0(); if o.veq(Self::splat(k)).all() { self.shl(k as u32) } else { self.lanes(o, |a, b| a.wrapping_shl(b as u32)) } }
        #[inline(always)] fn r(self, o: Self) -> Self { let k = o.lane0(); if o.veq(Self::splat(k)).all() { self.shr(k as u32) } else { self.lanes(o, |a, b| a.wrapping_shr(b as u32)) } }
    }
};
(@bits $t:ident $and:ident $or:ident $xor:ident $set1:ident) => {
    impl BitAnd for $t { type Output = Self; #[inline(always)] fn bitand(self, o: Self) -> Self { unsafe { $t($and(self.0, o.0)) } } }
    impl BitOr for $t { type Output = Self; #[inline(always)] fn bitor(self, o: Self) -> Self { unsafe { $t($or(self.0, o.0)) } } }
    impl BitXor for $t { type Output = Self; #[inline(always)] fn bitxor(self, o: Self) -> Self { unsafe { $t($xor(self.0, o.0)) } } }
    impl Not for $t { type Output = Self; #[inline(always)] fn not(self) -> Self { unsafe { $t($xor(self.0, $set1(-1))) } } }
}; }
vecs!(U8x32 Mx32 __m256i, 32, _mm256_set1_epi8 _mm256_loadu_si256 _mm256_storeu_si256 _mm256_blendv_epi8 _mm256_cmpeq_epi8 _mm256_movemask_epi8 _mm256_and_si256 _mm256_or_si256 _mm256_xor_si256 _mm256_add_epi8 _mm256_sub_epi8 _mm256_min_epu8 _mm256_max_epu8 _mm256_subs_epu8 _mm256_adds_epu8 _mm256_shuffle_epi8 _mm256_alignr_epi8 __m256i, u32::MAX);
vecs!(U8x16 Mx16 __m128i, 16, _mm_set1_epi8 _mm_loadu_si128 _mm_storeu_si128 _mm_blendv_epi8 _mm_cmpeq_epi8 _mm_movemask_epi8 _mm_and_si128 _mm_or_si128 _mm_xor_si128 _mm_add_epi8 _mm_sub_epi8 _mm_min_epu8 _mm_max_epu8 _mm_subs_epu8 _mm_adds_epu8 _mm_shuffle_epi8 _mm_alignr_epi8 __m128i, 0xffff);
pub fn slice_swap<T>(xs: &mut [T], i: u64, j: u64) { xs.swap(i as usize, j as usize) }
pub fn buf_slice_mut<T>(b: &mut Vec<T>, s: u64, e: u64) -> &mut [T] { &mut b[s as usize..e as usize] }
pub trait Bits { fn swap(self) -> Self; }
macro_rules! bt { ($($t:ty)*) => { $(impl Bits for $t { #[inline(always)] fn swap(self) -> Self { self.swap_bytes() } })* } }
bt! { u16 u32 u64 }
pub trait Cast<B> { fn cast(self) -> B; }
macro_rules! ct { ($($a:ty, $b:ty, $f:expr;)*) => { $(impl Cast<$b> for $a { #[inline(always)] fn cast(self) -> $b { $f(self) } })* } }
ct! { f32, u32, f32::to_bits; u32, f32, f32::from_bits; f64, u64, f64::to_bits; u64, f64, f64::from_bits; }
#[inline(always)] pub fn swap_bytes<T: Bits>(x: T) -> T { x.swap() }
#[inline(always)] pub fn bitcast<A: Cast<B>, B>(x: A) -> B { x.cast() }
#[inline(always)] pub fn target_os_enum() -> crate::generated::std_os_Os { crate::generated::std_os_Os::Linux }
pub fn store_u64_le(d: &mut [u8], at: u64, w: u64) { d[at as usize..][..8].copy_from_slice(&w.to_le_bytes()) }
pub fn buf_into_str_unchecked(mut b: Vec<u8>, n: u64) -> Str { b.truncate(n as usize); Str::from(String::from_utf8(b).unwrap()) }

impl PartialEq for U8x32 { fn eq(&self, o: &Self) -> bool { self.to_array() == o.to_array() } }
impl PartialEq for U8x16 { fn eq(&self, o: &Self) -> bool { self.to_array() == o.to_array() } }
/// 64 lanes as two AVX2 halves, as LLVM lowers it for x86-64-v3.
#[derive(Clone, Copy, Debug, PartialEq)] pub struct U8x64(pub U8x32, pub U8x32);
#[derive(Clone, Copy, Debug)] pub struct Mx64(pub Mx32, pub Mx32);
impl U8x64 {
    #[inline(always)] pub fn splat(b: u8) -> Self { U8x64(U8x32::splat(b), U8x32::splat(b)) }
    #[inline(always)] pub fn load_u(d: &[u8], at: u64) -> Self { U8x64(U8x32::load_u(d, at), U8x32::load_u(d, at + 32)) }
    #[inline(always)] pub fn load(d: &[u8], at: u64) -> Self { let s = &d[at as usize..][..64]; U8x64(U8x32::load(s, 0), U8x32::load(s, 32)) }
    #[inline(always)] pub fn veq(self, o: Self) -> Mx64 { Mx64(self.0.veq(o.0), self.1.veq(o.1)) }
    #[inline(always)] pub fn vne(self, o: Self) -> Mx64 { Mx64(self.0.vne(o.0), self.1.vne(o.1)) }
}
impl Mx64 { #[inline(always)] pub fn bitmask(self) -> u64 { self.0.bitmask() as u64 | (self.1.bitmask() as u64) << 32 } }
impl BitAnd for Mx64 { type Output = Self; #[inline(always)] fn bitand(self, o: Self) -> Self { Mx64(self.0 & o.0, self.1 & o.1) } }
impl BitOr for Mx64 { type Output = Self; #[inline(always)] fn bitor(self, o: Self) -> Self { Mx64(self.0 | o.0, self.1 | o.1) } }
// Only ever compared with each other, to ask whether two type parameters are the same type.
fn tid<T>() -> u64 { std::any::type_name::<T>().bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
pub fn type_id_lo<T>() -> u64 { tid::<T>() }
pub fn type_id_hi<T>() -> u64 { std::any::type_name::<T>().len() as u64 }
/// Every byte lane shifted by the same amount (x86 has no byte shift: shift 16-bit lanes, then mask).
impl U8x32 {
    #[inline(always)] pub fn shr(self, k: u32) -> Self { let k = k & 7; unsafe { U8x32(_mm256_and_si256(_mm256_srl_epi16(self.0, _mm_cvtsi32_si128(k as i32)), _mm256_set1_epi8((0xffu8 >> k) as i8))) } }
    #[inline(always)] pub fn shl(self, k: u32) -> Self { let k = k & 7; unsafe { U8x32(_mm256_and_si256(_mm256_sll_epi16(self.0, _mm_cvtsi32_si128(k as i32)), _mm256_set1_epi8((0xffu8 << k) as i8))) } }
}
/// Every byte lane shifted by the same amount (x86 has no byte shift: shift 16-bit lanes, then mask).
impl U8x16 {
    #[inline(always)] pub fn shr(self, k: u32) -> Self { let k = k & 7; unsafe { U8x16(_mm_and_si128(_mm_srl_epi16(self.0, _mm_cvtsi32_si128(k as i32)), _mm_set1_epi8((0xffu8 >> k) as i8))) } }
    #[inline(always)] pub fn shl(self, k: u32) -> Self { let k = k & 7; unsafe { U8x16(_mm_and_si128(_mm_sll_epi16(self.0, _mm_cvtsi32_si128(k as i32)), _mm_set1_epi8((0xffu8 << k) as i8))) } }
}
impl U8x32 {
    #[inline(always)] fn lane0(self) -> u8 { unsafe { _mm_cvtsi128_si32(_mm256_castsi256_si128(self.0)) as u8 } }
    #[cold] fn lanes(self, o: Self, f: fn(u8, u8) -> u8) -> Self { let (mut a, b) = (self.to_array(), o.to_array()); for i in 0..a.len() { a[i] = f(a[i], b[i]) } Self::from_array(a) }
}
impl U8x16 {
    #[inline(always)] fn lane0(self) -> u8 { unsafe { _mm_cvtsi128_si32(self.0) as u8 } }
    #[cold] fn lanes(self, o: Self, f: fn(u8, u8) -> u8) -> Self { let (mut a, b) = (self.to_array(), o.to_array()); for i in 0..a.len() { a[i] = f(a[i], b[i]) } Self::from_array(a) }
}

pub fn count_byte(d: &[u8], c: u8) -> u64 {
    let (v, mut n, mut i) = (U8x32::splat(c), 0u64, 0usize);
    while i + 32 <= d.len() { n += U8x32::load(d, i as u64).veq(v).bitmask().count_ones() as u64; i += 32 }
    n + d[i..].iter().filter(|&&b| b == c).count() as u64
}
/// Blood's shared monotonic clock.
pub fn now_ns() -> u64 { static T: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new(); T.get_or_init(std::time::Instant::now).elapsed().as_nanos() as u64 + 1 }
/// Interpreter step counter; always 0 in a native build.
pub fn steps() -> u64 { 0 }
pub const fn target_linux() -> bool { true }
pub const fn target_os() -> u8 { 0 }
pub fn buf_slice<T>(b: &Vec<T>, s: u64, e: u64) -> &[T] { &b[s as usize..e as usize] }
/// A scratch buffer that lives until the end of the function, as in Blood's region.
pub fn region_buf<T: Clone>(n: u64, x: &T) -> Vec<T> { vec![x.clone(); n as usize] }
pub fn store_u16_le(d: &mut [u8], at: u64, w: u16) { d[at as usize..][..2].copy_from_slice(&w.to_le_bytes()) }
pub fn store_u32_le(d: &mut [u8], at: u64, w: u32) { d[at as usize..][..4].copy_from_slice(&w.to_le_bytes()) }
pub fn rotate_left(x: u64, n: u64) -> u64 { x.rotate_left((n & 63) as u32) }
pub fn wrapping_add<T: Wr>(a: T, b: T) -> T { a.a(b) }
pub fn wrapping_sub<T: Wr>(a: T, b: T) -> T { a.s(b) }
#[inline(always)] pub fn wneg<T: Wr + Default>(a: T) -> T { T::default().s(a) }
/// A mapping owned by `owner`, valid until it is closed.
pub fn rt_slice_from_parts<'a, O>(_owner: &'a O, addr: u64, n: u64) -> &'a [u8] { if n == 0 { &[] } else { unsafe { std::slice::from_raw_parts(addr as *const u8, n as usize) } } }
/// Direct system calls through libc. Every call Blood declares `fails { Errno }` maps -1 to errno.
pub mod sys {
    use crate::generated::*;
    use super::Str;
    use std::ffi::{c_char, c_int, c_long, c_void, CString};
    mod c { use super::*; unsafe extern "C" {
        pub fn __errno_location() -> *mut c_int; pub fn close(f: c_int) -> c_int; pub fn fchmod(f: c_int, m: u32) -> c_int; pub fn fcntl(f: c_int, c: c_int, ...) -> c_int;
        pub fn fstat(f: c_int, s: *mut c_void) -> c_int; pub fn fstatat(d: c_int, p: *const c_char, s: *mut c_void, f: c_int) -> c_int; pub fn fsync(f: c_int) -> c_int;
        pub fn getcwd(b: *mut c_char, n: usize) -> *mut c_char; pub fn getentropy(b: *mut c_void, n: usize) -> c_int; pub fn getpid() -> c_int; pub fn getrlimit(r: c_int, l: *mut c_void) -> c_int;
        pub fn isatty(f: c_int) -> c_int; pub fn kill(p: c_int, s: c_int) -> c_int; pub fn lseek(f: c_int, o: i64, w: c_int) -> i64; pub fn lstat(p: *const c_char, s: *mut c_void) -> c_int;
        pub fn mkdir(p: *const c_char, m: u32) -> c_int; pub fn mkdirat(d: c_int, p: *const c_char, m: u32) -> c_int; pub fn open(p: *const c_char, f: c_int, ...) -> c_int; pub fn openat(d: c_int, p: *const c_char, f: c_int, ...) -> c_int;
        pub fn pipe2(p: *mut c_void, f: c_int) -> c_int; pub fn pread(f: c_int, b: *mut c_void, n: usize, o: i64) -> isize; pub fn read(f: c_int, b: *mut c_void, n: usize) -> isize; pub fn write(f: c_int, b: *const c_void, n: usize) -> isize;
        pub fn renameat(a: c_int, p: *const c_char, b: c_int, q: *const c_char) -> c_int; pub fn rmdir(p: *const c_char) -> c_int; pub fn unlink(p: *const c_char) -> c_int; pub fn unlinkat(d: c_int, p: *const c_char, f: c_int) -> c_int;
        pub fn uname(b: *mut c_void) -> c_int; pub fn waitpid(p: c_int, s: *mut c_void, o: c_int) -> c_int; pub fn syscall(n: c_long, ...) -> c_long;
        pub fn readlink(p: *const c_char, b: *mut c_char, n: usize) -> isize;
        pub fn posix_spawn_file_actions_init(a: *mut c_void) -> c_int; pub fn posix_spawn_file_actions_destroy(a: *mut c_void) -> c_int; pub fn posix_spawnattr_destroy(a: *mut c_void) -> c_int;
        pub fn posix_spawn_file_actions_adddup2(a: *mut c_void, f: c_int, t: c_int) -> c_int; pub fn posix_spawn_file_actions_addopen(a: *mut c_void, f: c_int, p: *const c_char, o: c_int, m: u32) -> c_int;
        pub fn posix_spawnp(pid: *mut c_void, p: *const c_char, a: *const c_void, t: *const c_void, v: *const *const c_char, e: *const *const c_char) -> c_int;
        pub fn mmap(a: *mut c_void, n: usize, p: c_int, f: c_int, d: c_int, o: i64) -> *mut c_void; pub fn munmap(a: *mut c_void, n: usize) -> c_int;
    } }
    pub fn errno() -> i32 { unsafe { *c::__errno_location() } }
    pub fn fail(code: i32) -> Fail { Fail::std_os_Errno(std_os_Errno { code }) }
    fn ck<T: Copy + PartialEq + From<i8>>(r: T) -> Result<T, Fail> { if r == T::from(-1i8) { Err(fail(errno())) } else { Ok(r) } }
    fn cs(p: &str) -> Result<CString, Fail> { CString::new(p).map_err(|_| fail(22)) }
    // SAFETY (all): pointers come from live Rust slices or #[repr(C)] buffers of the size the kernel expects.
    fn at(p: std_RawCPath) -> *const c_char { p.addr as *const c_char }
    fn mp<T>(x: &mut T) -> *mut c_void { x as *mut T as *mut c_void }
    pub fn __errno_location() -> Option<std_ffi_Ptr<i32>> { Some(std_ffi_Ptr { addr: unsafe { c::__errno_location() } as u64, ph: std::marker::PhantomData }) }
    pub fn close_e(f: i32) -> Result<i32, Fail> { ck(unsafe { c::close(f) }) }
    pub fn fstatat(d: i32, p: std_RawCPath, s: &mut std_sys_CStat, f: i32) -> Result<i32, Fail> { ck(unsafe { c::fstatat(d, at(p), mp(s), f) }) }
    pub fn openat(d: i32, p: std_RawCPath, f: i32, m: u32) -> Result<i32, Fail> { ck(unsafe { c::openat(d, at(p), f, m) }) }
    pub fn mkdirat(d: i32, p: std_RawCPath, m: u32) -> Result<i32, Fail> { ck(unsafe { c::mkdirat(d, at(p), m) }) }
    pub fn unlinkat(d: i32, p: std_RawCPath, f: i32) -> Result<i32, Fail> { ck(unsafe { c::unlinkat(d, at(p), f) }) }
    pub fn renameat(a: i32, p: std_RawCPath, b: i32, q: std_RawCPath) -> Result<i32, Fail> { ck(unsafe { c::renameat(a, at(p), b, at(q)) }) }
    pub fn readlink(p: &str, b: &mut [u8]) -> Result<i64, Fail> { let p = cs(p)?; ck(unsafe { c::readlink(p.as_ptr(), b.as_mut_ptr() as *mut c_char, b.len()) } as i64) }
    pub fn getrlimit(r: i32, l: &mut std_RlimitBuf) -> Result<i32, Fail> { ck(unsafe { c::getrlimit(r, mp(l)) }) }
    pub fn uname(b: &mut std_os_UtsName) -> i32 { unsafe { c::uname(mp(b)) } }
    pub fn pipe2(p: &mut std_sys_PipePair, f: i32) -> Result<i32, Fail> { ck(unsafe { c::pipe2(mp(p), f) }) }
    pub fn waitpid(p: i32, s: &mut std_sys_SpawnStatus, o: i32) -> Result<i32, Fail> { ck(unsafe { c::waitpid(p, mp(s), o) }) }
    pub fn syscall3<T>(n: i64, a: i64, b: &mut T) -> Result<i64, Fail> { ck(unsafe { c::syscall(n, a, mp(b)) }) }
    pub fn syscall4(n: i64, a: i64, b: std_ffi_MutPtr<u8>, k: u64) -> Result<i64, Fail> { ck(unsafe { c::syscall(n, a, b.addr as *mut c_void, k) }) }
    pub fn posix_spawn_file_actions_init(a: &mut std_sys_SpawnActions) -> i32 { unsafe { c::posix_spawn_file_actions_init(mp(a)) } }
    pub fn posix_spawn_file_actions_destroy(a: &mut std_sys_SpawnActions) -> i32 { unsafe { c::posix_spawn_file_actions_destroy(mp(a)) } }
    pub fn posix_spawn_file_actions_adddup2(a: &mut std_sys_SpawnActions, f: i32, t: i32) -> i32 { unsafe { c::posix_spawn_file_actions_adddup2(mp(a), f, t) } }
    pub fn posix_spawn_file_actions_addopen(a: &mut std_sys_SpawnActions, f: i32, p: &str, o: i32, m: u16) -> i32 { let Ok(p) = CString::new(p) else { return 22 }; unsafe { c::posix_spawn_file_actions_addopen(mp(a), f, p.as_ptr(), o, m as u32) } }
    pub fn posix_spawnattr_destroy(a: &mut std_sys_SpawnAttrs) -> i32 { unsafe { c::posix_spawnattr_destroy(mp(a)) } }
    /// Returns the error number itself, as the C function does.
    pub fn posix_spawnp(pid: &mut std_sys_SpawnPid, path: &str, acts: Option<std_sys_SpawnActions>, attrs: Option<std_sys_SpawnAttrs>, argv: &std_Vec<Str>, envp: &std_Vec<Str>) -> Result<i32, Fail> {
        let own = |v: &std_Vec<Str>| v.items.iter().map(|s| cs(s)).collect::<Result<Vec<_>, _>>();
        let (p, a, e) = (cs(path)?, own(argv)?, own(envp)?);
        let ptrs = |v: &Vec<CString>| v.iter().map(|s| s.as_ptr()).chain([std::ptr::null()]).collect::<Vec<_>>();
        let (ap, ep) = (ptrs(&a), ptrs(&e));
        let opt = |x: Option<*const c_void>| x.unwrap_or(std::ptr::null());
        Ok(unsafe { c::posix_spawnp(mp(pid), p.as_ptr(), opt(acts.as_ref().map(|x| x as *const _ as *const c_void)), opt(attrs.as_ref().map(|x| x as *const _ as *const c_void)), ap.as_ptr(), ep.as_ptr()) })
    }
    pub fn close(f: i32) -> i32 { unsafe { c::close(f) } }
    pub fn fchmod(f: i32, m: u32) -> Result<i32, Fail> { ck(unsafe { c::fchmod(f, m) }) }
    pub fn fcntl(f: i32, c: i32, a: i32) -> Result<i32, Fail> { ck(unsafe { c::fcntl(f, c, a) }) }
    pub fn fstat(f: i32, s: &mut std_sys_CStat) -> Result<i32, Fail> { ck(unsafe { c::fstat(f, s as *mut _ as *mut c_void) }) }
    pub fn fsync(f: i32) -> Result<i32, Fail> { ck(unsafe { c::fsync(f) }) }
    pub fn getcwd(b: &mut [u8]) -> u64 { unsafe { c::getcwd(b.as_mut_ptr() as *mut c_char, b.len()) as u64 } }
    pub fn getentropy(b: &mut [u8]) -> Result<i32, Fail> { ck(unsafe { c::getentropy(b.as_mut_ptr() as *mut c_void, b.len()) }) }
    pub fn getpid() -> i32 { unsafe { c::getpid() } }
    pub fn isatty(f: i32) -> i32 { unsafe { c::isatty(f) } }
    pub fn kill(p: i32, s: i32) -> i32 { unsafe { c::kill(p, s) } }
    pub fn lseek(f: i32, o: i64, w: i32) -> Result<i64, Fail> { ck(unsafe { c::lseek(f, o, w) }) }
    pub fn lstat(p: &str, s: &mut std_sys_CStat) -> Result<i32, Fail> { let p = cs(p)?; ck(unsafe { c::lstat(p.as_ptr(), s as *mut _ as *mut c_void) }) }
    pub fn mkdir(p: &str, m: u32) -> Result<i32, Fail> { let p = cs(p)?; ck(unsafe { c::mkdir(p.as_ptr(), m) }) }
    pub fn open(p: &str, f: i32, m: u32) -> Result<i32, Fail> { let p = cs(p)?; ck(unsafe { c::open(p.as_ptr(), f, m) }) }
    pub fn rmdir(p: &str) -> Result<i32, Fail> { let p = cs(p)?; ck(unsafe { c::rmdir(p.as_ptr()) }) }
    pub fn unlink(p: &str) -> Result<i32, Fail> { let p = cs(p)?; ck(unsafe { c::unlink(p.as_ptr()) }) }
    pub fn pread(f: i32, b: &mut [u8], o: i64) -> Result<i64, Fail> { ck(unsafe { c::pread(f, b.as_mut_ptr() as *mut c_void, b.len(), o) } as i64) }
    pub fn read(f: i32, b: &mut [u8]) -> Result<i64, Fail> { ck(unsafe { c::read(f, b.as_mut_ptr() as *mut c_void, b.len()) } as i64) }
    pub fn write(f: i32, b: &[u8]) -> Result<i64, Fail> { ck(unsafe { c::write(f, b.as_ptr() as *const c_void, b.len()) } as i64) }
    pub fn map_ro(f: i32, n: u64) -> Result<u64, Fail> { let p = unsafe { c::mmap(std::ptr::null_mut(), n as usize, 1, 2, f, 0) } as i64; ck(p).map(|p| p as u64) }
    pub fn unmap(a: u64, n: u64) -> Result<i32, Fail> { ck(unsafe { c::munmap(a as *mut c_void, n as usize) }) }
}

pub fn push_base64(s: &mut Str, d: &[u8], url: bool, pad: bool) {
    let t: &[u8; 64] = if url { b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_" } else { b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/" };
    for c in d.chunks(3) {
        let w = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { if i <= c.len() { s.push(t[(w >> (18 - 6 * i)) as usize & 63] as char) } else if pad { s.push('=') } }
    }
}

// ---- addresses
pub fn atomic_addr<T>(x: &T) -> u64 { x as *const T as u64 }
/// Blood reads the data pointer out of the buffer header; here the header "address" is the buffer itself.
pub fn bytes_hdr(b: &Vec<u8>) -> u64 { if b.capacity() == 0 { 0 } else { b.as_ptr() as u64 } }
pub fn hdr_data(base: u64, off: u64) -> u64 { assert!(off == 0); base }
pub fn rt_slice_ptr(b: &mut [u8]) -> u64 { b.as_mut_ptr() as u64 }
/// Only used on errno's own address.
pub fn rt_load_u8(base: u64, off: u64) -> u8 { unsafe { *((base + off) as *const u8) } }
/// A view of one heap field that stays valid while other fields of the same value change; Blood's
/// ownership check already proved the field is not written while the view lives.
pub fn alias<'a, T>(x: &[T]) -> &'a [T] { unsafe { std::slice::from_raw_parts(x.as_ptr(), x.len()) } }

// ---- small vectors, written as arrays for LLVM to vectorize
macro_rules! arrv { ($($V:ident $M:ident $t:ty, $n:literal $al:literal;)*) => { $(
    #[derive(Clone, Copy, Debug, PartialEq)] #[repr(align($al))] pub struct $V(pub [$t; $n]);
    impl $V {
        #[inline(always)] pub fn splat(x: $t) -> Self { $V([x; $n]) }
        #[inline(always)] pub fn from_array(a: [$t; $n]) -> Self { $V(a) }
        #[inline(always)] pub fn to_array(self) -> [$t; $n] { self.0 }
        #[inline(always)] pub fn lane(self, i: u64) -> $t { self.0[i as usize] }
        #[inline(always)] pub fn store_slice(self, d: &mut [$t], at: u64) { d[at as usize..][..$n].copy_from_slice(&self.0) }
        #[inline(always)] pub fn store_u(self, d: &mut [u8], at: u64) { self.store(d, at) }
        #[inline(always)] pub fn store(self, d: &mut [u8], at: u64) { let d = &mut d[at as usize..][..$n * size_of::<$t>() as usize]; for i in 0..$n { let k = size_of::<$t>() as usize; d[i * k..][..k].copy_from_slice(&self.0[i].to_le_bytes()) } }
        #[inline(always)] fn zip(self, o: Self, f: impl Fn($t, $t) -> $t) -> Self { let mut r = self.0; for i in 0..$n { r[i] = f(r[i], o.0[i]) } $V(r) }
    }
    impl Wr for $V {
        #[inline(always)] fn a(self, o: Self) -> Self { self.zip(o, <$t>::wrapping_add) } #[inline(always)] fn s(self, o: Self) -> Self { self.zip(o, <$t>::wrapping_sub) }
        #[inline(always)] fn m(self, o: Self) -> Self { self.zip(o, <$t>::wrapping_mul) }
        #[inline(always)] fn l(self, o: Self) -> Self { self.zip(o, |a, b| a.wrapping_shl(b as u32)) } #[inline(always)] fn r(self, o: Self) -> Self { self.zip(o, |a, b| a.wrapping_shr(b as u32)) }
    }
    impl BitAnd for $V { type Output = Self; #[inline(always)] fn bitand(self, o: Self) -> Self { self.zip(o, |a, b| a & b) } }
    impl BitOr for $V { type Output = Self; #[inline(always)] fn bitor(self, o: Self) -> Self { self.zip(o, |a, b| a | b) } }
)* } }
arrv! { U32x4 Mx4 u32, 4 16; U32x8 Mx8 u32, 8 32; I32x4 Mx4 i32, 4 16; I16x8 Mx8 i16, 8 16; U16x16 Mx16 u16, 16 32; }
#[derive(Clone, Copy, Debug)] pub struct Mx4(u32);
impl Mx4 { #[inline(always)] pub fn bitmask(self) -> u32 { self.0 } }
impl U32x4 {
    #[inline(always)] pub fn load_u(d: &[u32], at: u64) -> Self { Self::load(d, at) }
    #[inline(always)] pub fn load(d: &[u32], at: u64) -> Self { U32x4(d[at as usize..][..4].try_into().unwrap()) }
    #[inline(always)] pub fn veq(self, o: Self) -> Mx4 { unsafe { Mx4(_mm_movemask_ps(_mm_castsi128_ps(_mm_cmpeq_epi32(std::mem::transmute(self), std::mem::transmute(o)))) as u32) } }
}
impl I16x8 { #[inline(always)] pub fn madd(self, o: Self) -> I32x4 { unsafe { std::mem::transmute(_mm_madd_epi16(std::mem::transmute(self), std::mem::transmute(o))) } } }
#[derive(Clone, Copy, Debug)] pub struct I8x16(__m128i);
impl I8x16 {
    #[inline(always)] pub fn splat(x: i8) -> Self { unsafe { I8x16(_mm_set1_epi8(x)) } }
    #[inline(always)] pub fn load_u(d: &[u8], at: u64) -> Self { I8x16(U8x16::load_u(d, at).0) }
    #[inline(always)] pub fn load(d: &[u8], at: u64) -> Self { I8x16(U8x16::load(d, at).0) }
    #[inline(always)] pub fn vlt(self, o: Self) -> Mx16 { unsafe { Mx16(_mm_cmplt_epi8(self.0, o.0)) } }
    #[inline(always)] pub fn veq(self, o: Self) -> Mx16 { unsafe { Mx16(_mm_cmpeq_epi8(self.0, o.0)) } }
}
impl U8x32 { #[inline(always)] pub fn in_range(self, lo: u8, hi: u8) -> Mx32 { assert!(lo <= hi); self.s(Self::splat(lo)).vle(Self::splat(hi - lo)) } }
impl U8x16 {
    #[inline(always)] pub fn in_range(self, lo: u8, hi: u8) -> Mx16 { assert!(lo <= hi); self.s(Self::splat(lo)).vle(Self::splat(hi - lo)) }
    #[inline(always)] pub fn lane(self, i: u64) -> u8 { self.to_array()[i as usize] }
}

/// Lane `i` reads `prev[k + i]` while that is in range, then `cur`; traps past the full width.
impl U8x16 { #[inline(always)] pub fn alignr(self, cur: Self, k: u32) -> Self { unsafe { U8x16(match k { 0 => _mm_alignr_epi8::<0>(cur.0, self.0), 1 => _mm_alignr_epi8::<1>(cur.0, self.0), 2 => _mm_alignr_epi8::<2>(cur.0, self.0), 3 => _mm_alignr_epi8::<3>(cur.0, self.0), 4 => _mm_alignr_epi8::<4>(cur.0, self.0), 5 => _mm_alignr_epi8::<5>(cur.0, self.0), 6 => _mm_alignr_epi8::<6>(cur.0, self.0), 7 => _mm_alignr_epi8::<7>(cur.0, self.0), 8 => _mm_alignr_epi8::<8>(cur.0, self.0), 9 => _mm_alignr_epi8::<9>(cur.0, self.0), 10 => _mm_alignr_epi8::<10>(cur.0, self.0), 11 => _mm_alignr_epi8::<11>(cur.0, self.0), 12 => _mm_alignr_epi8::<12>(cur.0, self.0), 13 => _mm_alignr_epi8::<13>(cur.0, self.0), 14 => _mm_alignr_epi8::<14>(cur.0, self.0), 15 => _mm_alignr_epi8::<15>(cur.0, self.0), 16 => _mm_alignr_epi8::<16>(cur.0, self.0), _ => panic!("bounds_check: alignr") }) } } }
impl U8x32 { #[inline(always)] pub fn alignr(self, cur: Self, k: u32) -> Self { unsafe {
    let mid = _mm256_permute2x128_si256::<0x21>(self.0, cur.0); // high half of prev, low half of cur
    U8x32(match k { 0 => _mm256_alignr_epi8::<0>(mid, self.0), 1 => _mm256_alignr_epi8::<1>(mid, self.0), 2 => _mm256_alignr_epi8::<2>(mid, self.0), 3 => _mm256_alignr_epi8::<3>(mid, self.0), 4 => _mm256_alignr_epi8::<4>(mid, self.0), 5 => _mm256_alignr_epi8::<5>(mid, self.0), 6 => _mm256_alignr_epi8::<6>(mid, self.0), 7 => _mm256_alignr_epi8::<7>(mid, self.0), 8 => _mm256_alignr_epi8::<8>(mid, self.0), 9 => _mm256_alignr_epi8::<9>(mid, self.0), 10 => _mm256_alignr_epi8::<10>(mid, self.0), 11 => _mm256_alignr_epi8::<11>(mid, self.0), 12 => _mm256_alignr_epi8::<12>(mid, self.0), 13 => _mm256_alignr_epi8::<13>(mid, self.0), 14 => _mm256_alignr_epi8::<14>(mid, self.0), 15 => _mm256_alignr_epi8::<15>(mid, self.0), 16 => _mm256_alignr_epi8::<0>(cur.0, mid), 17 => _mm256_alignr_epi8::<1>(cur.0, mid), 18 => _mm256_alignr_epi8::<2>(cur.0, mid), 19 => _mm256_alignr_epi8::<3>(cur.0, mid), 20 => _mm256_alignr_epi8::<4>(cur.0, mid), 21 => _mm256_alignr_epi8::<5>(cur.0, mid), 22 => _mm256_alignr_epi8::<6>(cur.0, mid), 23 => _mm256_alignr_epi8::<7>(cur.0, mid), 24 => _mm256_alignr_epi8::<8>(cur.0, mid), 25 => _mm256_alignr_epi8::<9>(cur.0, mid), 26 => _mm256_alignr_epi8::<10>(cur.0, mid), 27 => _mm256_alignr_epi8::<11>(cur.0, mid), 28 => _mm256_alignr_epi8::<12>(cur.0, mid), 29 => _mm256_alignr_epi8::<13>(cur.0, mid), 30 => _mm256_alignr_epi8::<14>(cur.0, mid), 31 => _mm256_alignr_epi8::<15>(cur.0, mid), 32 => _mm256_alignr_epi8::<16>(cur.0, mid), _ => panic!("bounds_check: alignr") }) } } }

/// CRC-32 (IEEE) with carry-less multiply, behind a CPU check as in Blood; takes and returns a finished CRC.
pub fn crc32_ieee_update(crc: u32, d: &[u8]) -> u32 {
    if d.len() < 64 || !is_x86_feature_detected!("pclmulqdq") { return crate::generated::std_hash_crc32_tables_from(crc, d); }
    let n = d.len() & !15;
    let c = unsafe { crc_fold(!crc, &d[..n]) };
    if n == d.len() { !c } else { crate::generated::std_hash_crc32_tables_from(!c, &d[n..]) }
}
/// Folding constants from Intel's "Fast CRC Computation Using PCLMULQDQ". Needs len >= 64 and a multiple of 16.
#[target_feature(enable = "pclmulqdq,sse4.1")]
unsafe fn crc_fold(c: u32, d: &[u8]) -> u32 { unsafe {
    assert!(d.len() >= 64 && d.len() % 16 == 0);
    let ld = |i: usize| _mm_loadu_si128(d[i..i + 16].as_ptr() as *const __m128i);
    let fold = |x: __m128i, y: __m128i, k: __m128i| _mm_xor_si128(_mm_xor_si128(_mm_clmulepi64_si128::<0x00>(x, k), _mm_clmulepi64_si128::<0x11>(x, k)), y);
    let (k12, k34) = (_mm_set_epi64x(0x1c6e41596, 0x154442bd4), _mm_set_epi64x(0x0ccaa009e, 0x1751997d0));
    let mut x = [_mm_xor_si128(ld(0), _mm_cvtsi32_si128(c as i32)), ld(16), ld(32), ld(48)];
    let mut i = 64;
    while i + 64 <= d.len() { for j in 0..4 { x[j] = fold(x[j], ld(i + 16 * j), k12) } i += 64 }
    let mut a = fold(fold(fold(x[0], x[1], k34), x[2], k34), x[3], k34);
    while i < d.len() { a = fold(a, ld(i), k34); i += 16 }
    let m = _mm_setr_epi32(!0, 0, !0, 0);
    a = _mm_xor_si128(_mm_srli_si128::<8>(a), _mm_clmulepi64_si128::<0x10>(a, k34));
    a = _mm_xor_si128(_mm_srli_si128::<4>(a), _mm_clmulepi64_si128::<0x00>(_mm_and_si128(a, m), _mm_set_epi64x(0, 0x163cd6124)));
    let pu = _mm_set_epi64x(0x1f7011641, 0x1db710641);
    let t = _mm_and_si128(_mm_clmulepi64_si128::<0x10>(_mm_and_si128(a, m), pu), m);
    _mm_extract_epi32::<1>(_mm_xor_si128(_mm_clmulepi64_si128::<0x00>(t, pu), a)) as u32
} }

#[cfg(test)]
mod tests {
    use super::*;
    fn rng(s: &mut u64) -> u8 { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; (*s >> 24) as u8 }
    macro_rules! check { ($name:ident $V:ident $n:literal) => { #[test] fn $name() {
        let mut s = 0x9e3779b97f4a7c15u64;
        for round in 0..4000 {
            let mut a = [0u8; $n]; let mut b = [0u8; $n];
            for i in 0..$n { a[i] = rng(&mut s); b[i] = if round % 3 == 0 { a[i].wrapping_add(rng(&mut s) % 3).wrapping_sub(1) } else if round % 3 == 1 { rng(&mut s) % 40 } else { rng(&mut s) } }
            let (x, y) = ($V::from_array(a), $V::from_array(b));
            let m = |f: &dyn Fn(usize) -> bool| (0..$n).fold(0u32, |r, i| r | (f(i) as u32) << i);
            let v = |f: &dyn Fn(usize) -> u8| { let mut r = [0u8; $n]; for i in 0..$n { r[i] = f(i) } r };
            assert_eq!(x.veq(y).bitmask(), m(&|i| a[i] == b[i])); assert_eq!(x.vne(y).bitmask(), m(&|i| a[i] != b[i]));
            assert_eq!(x.vlt(y).bitmask(), m(&|i| a[i] < b[i])); assert_eq!(x.vgt(y).bitmask(), m(&|i| a[i] > b[i]));
            assert_eq!(x.vle(y).bitmask(), m(&|i| a[i] <= b[i])); assert_eq!(x.vge(y).bitmask(), m(&|i| a[i] >= b[i]));
            assert_eq!(x.min(y).to_array(), v(&|i| a[i].min(b[i]))); assert_eq!(x.max(y).to_array(), v(&|i| a[i].max(b[i])));
            assert_eq!(x.sat_add(y).to_array(), v(&|i| a[i].saturating_add(b[i]))); assert_eq!(x.sat_sub(y).to_array(), v(&|i| a[i].saturating_sub(b[i])));
            assert_eq!(x.a(y).to_array(), v(&|i| a[i].wrapping_add(b[i]))); assert_eq!(x.s(y).to_array(), v(&|i| a[i].wrapping_sub(b[i])));
            assert_eq!((x & y).to_array(), v(&|i| a[i] & b[i])); assert_eq!((x | y).to_array(), v(&|i| a[i] | b[i])); assert_eq!((x ^ y).to_array(), v(&|i| a[i] ^ b[i])); assert_eq!((!x).to_array(), v(&|i| !a[i]));
            assert_eq!(x.swizzle(y).to_array(), v(&|i| if b[i] < 16 { a[(i & !15) + b[i] as usize] } else { 0 }));
            assert_eq!(x.to_ascii_lower().to_array(), v(&|i| a[i].to_ascii_lowercase()));
            assert_eq!($V::select(x.vlt(y), x, y).to_array(), v(&|i| if a[i] < b[i] { a[i] } else { b[i] }));
            let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0])); assert_eq!(x.in_range(lo, hi).bitmask(), m(&|i| a[i] >= lo && a[i] <= hi));
            let k = (round % 8) as u32; assert_eq!(x.shl(k).to_array(), v(&|i| a[i] << k)); assert_eq!(x.shr(k).to_array(), v(&|i| a[i] >> k));
            assert_eq!(x.l(y & $V::splat(7)).to_array(), v(&|i| a[i] << (b[i] & 7))); assert_eq!(x.r(y & $V::splat(7)).to_array(), v(&|i| a[i] >> (b[i] & 7)));
            for k in 0..=$n { assert_eq!(x.alignr(y, k as u32).to_array(), v(&|i| if k + i < $n { a[k + i] } else { b[k + i - $n] }), "alignr {k}") }
        }
    } } }
    check! { u8x16_matches_scalar U8x16 16 } check! { u8x32_matches_scalar U8x32 32 }
    #[test] fn small_vectors_match_scalar() {
        let mut s = 7u64; let mut w = || { let mut r = 0u32; for _ in 0..4 { r = r << 8 | rng(&mut s) as u32 } r };
        for _ in 0..4000 {
            let a = [(); 8].map(|_| w() as i16); let b = [(); 8].map(|_| w() as i16); let m = I16x8::from_array(a).madd(I16x8::from_array(b)).to_array();
            for i in 0..4 { assert_eq!(m[i], (a[2 * i] as i32 * b[2 * i] as i32).wrapping_add(a[2 * i + 1] as i32 * b[2 * i + 1] as i32)) }
            let c = [(); 4].map(|_| w() % 3); let d = [(); 4].map(|_| w() % 3); assert_eq!(U32x4(c).veq(U32x4(d)).bitmask(), (0..4).fold(0, |r, i| r | ((c[i] == d[i]) as u32) << i));
            let e = [(); 16].map(|_| w() as u8); let f = w() as i8; let v = I8x16::load(&e, 0);
            assert_eq!(v.vlt(I8x16::splat(f)).bitmask(), (0..16).fold(0, |r, i| r | (((e[i] as i8) < f) as u32) << i)); assert_eq!(v.veq(I8x16::splat(f)).bitmask(), (0..16).fold(0, |r, i| r | ((e[i] as i8 == f) as u32) << i));
        }
    }
    #[test] fn crc_matches_bitwise() {
        let mut s = 3u64; let d: Vec<u8> = (0..9000).map(|_| rng(&mut s)).collect();
        let slow = |c: u32, d: &[u8]| { let mut c = !c; for &b in d { c ^= b as u32; for _ in 0..8 { c = if c & 1 != 0 { c >> 1 ^ 0xedb88320 } else { c >> 1 } } } !c };
        assert_eq!(slow(0, b"123456789"), 0xcbf43926);
        for n in (32..700).chain([4095, 4096, 4097, 8191, 9000 - 5]) { for at in [0, 1, 5] { assert_eq!(crc32_ieee_update(0x1234567, &d[at..at + n]), slow(0x1234567, &d[at..at + n]), "len {n}") } }
    }
    #[test] fn base64_known_values() {
        for (i, o) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] { let mut s = Str::const_new(""); push_base64(&mut s, i.as_bytes(), false, true); assert_eq!(s, o) }
    }
}
