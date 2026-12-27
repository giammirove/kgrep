//! Search improvements that are not in Blood's bgrep. Everything else in this program follows
//! bgrep's own way of searching; the few places that call into this file are listed in
//! DEVIATIONS.md under "Added for speed". A build with `--features plain` leaves them out, to compare
//! the languages with the same code.

use crate::generated::*;
use crate::rt;

const ON: bool = !cfg!(feature = "plain");

/// Adds a non-ASCII character to the text a match must contain. bgrep collects ASCII only, so
/// it has nothing to look for in a pattern such as `\w+\s+Холмс\s+\w+` and runs the regex engine
/// on every line. Text that ignores case stays ASCII only, as that search folds ASCII letters.
pub fn required_push_char(run: &mut std_Vec<regex_RequiredLiteral>, set: &regex_Set) -> bool {
    if !ON { return false }
    let Some(c) = regex_literal_scalar(set).filter(|c| *c >= 128) else { return false };
    let Some(c) = char::from_u32(c as u32) else { return false };
    let mut buf = [0u8; 4];
    let s = c.encode_utf8(&mut buf);
    let fits = |l: &regex_RequiredLiteral| !l.fold && l.text.len() + s.len() <= regex_LITERAL_LIMIT as usize;
    if run.items.is_empty() || !run.items.iter().all(fits) {
        return false;
    }
    for l in run.items.iter_mut() {
        rt::str_push(&mut l.text, s);
    }
    true
}

/// Whether an ASCII byte may follow the text collected so far (see `required_push_char`).
pub fn required_may_push(run: &std_Vec<regex_RequiredLiteral>, fold: bool) -> bool {
    !fold || run.items.iter().all(|l| l.text.is_ascii())
}

const WINDOW: usize = 4;

/// Four bytes in a row to look for in a word: the values each can have (several when case is
/// ignored), and how far from the start of the word they can be. That distance isn't fixed when
/// a letter before them has forms of different length: `д` is two bytes, its old form `ᲁ` three.
#[derive(Clone, Debug, PartialEq)]
pub struct Window { bytes: [Vec<u8>; WINDOW], min_off: usize, max_off: usize }

/// A guess of how rare the bytes of a letter are, for each byte.
fn rarity(forms: &[char]) -> Vec<u32> {
    let mut out: Vec<u32> = match forms[0].len_utf8() {
        1 => vec![255u32.saturating_sub(forms.iter().filter(|c| c.is_ascii()).map(|&c| regex_BYTE_FREQ[c as usize] as u32).max().unwrap())],
        // The first byte is nearly the same for a whole alphabet; the last one tells letters apart.
        n => (1..=n).map(|i| match i == n { false => 20, true if forms.len() == 1 && forms[0].is_uppercase() => 240, true => 180 }).collect(),
    };
    if forms.iter().any(|c| c.len_utf8() != forms[0].len_utf8()) {
        *out.last_mut().unwrap() /= 2;
    }
    out
}

/// The window of a word that is likely to be the rarest. `letters` has the forms of each letter.
fn window(letters: &[Vec<char>]) -> Option<Window> {
    let min = |l: &Vec<char>| l.iter().map(|c| c.len_utf8()).min().unwrap();
    let max = |l: &Vec<char>| l.iter().map(|c| c.len_utf8()).max().unwrap();
    let rare: Vec<Vec<u32>> = letters.iter().map(|l| rarity(l)).collect();
    let mut best: Option<(u32, usize)> = None;
    for s in 0..letters.len() {
        if letters[s..].iter().map(min).sum::<usize>() < WINDOW { break }
        let score = rare[s..].iter().flatten().take(WINDOW).sum::<u32>();
        if best.is_none_or(|b| score > b.0) { best = Some((score, s)) }
    }
    let (_, s) = best?;
    let mut w = Window { bytes: Default::default(), min_off: letters[..s].iter().map(min).sum(), max_off: letters[..s].iter().map(max).sum() };
    // Every way to write the letters from `s` on, as far as the window reaches.
    let mut texts = vec![String::new()];
    for l in &letters[s..] {
        if texts.iter().all(|t| t.len() >= WINDOW) { break }
        texts = texts.iter().flat_map(|t| l.iter().map(move |c| if t.len() < WINDOW { format!("{t}{c}") } else { t.clone() })).collect();
    }
    for t in &texts {
        for (i, set) in w.bytes.iter_mut().enumerate() {
            if !set.contains(&t.as_bytes()[i]) { set.push(t.as_bytes()[i]) }
        }
    }
    Some(w)
}

/// The window of a word when case is ignored.
pub fn fold_window(scalars: &std_Vec<u32>, folds: &[regex_ucd_Fold]) -> Option<Window> {
    let forms = |&c: &u32| bgrep_fold_class_members(c, folds).items.iter().map(|&c| char::from_u32(c)).collect::<Option<Vec<char>>>();
    window(&scalars.items.iter().map(forms).collect::<Option<Vec<_>>>()?)
}

/// Looks for up to eight words in one pass. For each word it compares the four bytes in a row
/// that are likely to be the rarest, wherever they are in the word. This is the table lookup of
/// Teddy (from Hyperscan, also used by ripgrep), which compares the first bytes of each word.
#[derive(Clone, Debug, PartialEq)]
pub struct Words { lo: [[u8; 16]; WINDOW], hi: [[u8; 16]; WINDOW], off: Vec<(usize, usize)>, max_off: usize }

impl Words {
    fn new<'a>(windows: impl Iterator<Item = Option<&'a Window>>) -> Option<Words> {
        let mut t = Words { lo: [[0; 16]; WINDOW], hi: [[0; 16]; WINDOW], off: Vec::new(), max_off: 0 };
        for (k, w) in windows.enumerate() {
            let w = w?;
            if k == 8 { return None }
            for (i, bytes) in w.bytes.iter().enumerate() {
                for &b in bytes {
                    t.lo[i][(b & 15) as usize] |= 1 << k;
                    t.hi[i][(b >> 4) as usize] |= 1 << k;
                }
            }
            t.off.push((w.min_off, w.max_off));
            t.max_off = t.max_off.max(w.max_off);
        }
        (t.off.len() >= 2).then_some(t)
    }

    /// For words that must match exactly. Only for text that isn't plain ASCII, where bgrep's
    /// own scanners do well.
    pub fn exact(needles: &std_Vec<std_Vec<u8>>, fold: bool) -> Option<Words> {
        let n = &needles.items;
        if !ON || fold || n.len() < 4 || n.len() > 8 || n.iter().any(|w| w.items.is_ascii()) {
            return None;
        }
        let windows: Vec<Option<Window>> = n.iter().map(|w| {
            window(&std::str::from_utf8(&w.items).ok()?.chars().map(|c| vec![c]).collect::<Vec<_>>())
        }).collect();
        Words::new(windows.iter().map(|w| w.as_ref()))
    }

    /// For words with case ignored. Building the tables isn't worth it for a small file.
    pub fn folded(needles: &[bgrep_FoldNeedle], data: &[u8]) -> Option<Words> {
        if !ON || data.len() < 4096 { return None }
        Words::new(needles.iter().map(|f| f.window.as_ref()))
    }

    /// The first match in `data[from..]`; of two that start at the same place, the word given
    /// first. `check(k, at)` returns the end of word `k` if it is at `at`.
    #[inline(always)]
    fn find(&self, data: &[u8], from: usize, check: impl Fn(usize, usize) -> Option<usize>) -> Option<bgrep_Submatch> {
        let mut best: Option<(usize, usize, usize)> = None;
        // Tries the words in `bits` with their four bytes at `p`; true when the search is over.
        let mut hit = |p: usize, mut bits: u8| -> bool {
            if best.is_some_and(|b| p > b.0 + self.max_off) { return true }
            while bits != 0 {
                let k = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let (near, far) = self.off[k];
                for at in p.saturating_sub(far).max(from)..(p + 1).saturating_sub(near) {
                    if best.is_some_and(|b| (b.0, b.1) <= (at, k)) { break }
                    if let Some(end) = check(k, at) { best = Some((at, k, end)) }
                }
            }
            false
        };
        let mut p = from;
        let mut over = false;
        #[cfg(target_feature = "avx2")]
        unsafe {
            use std::arch::x86_64::*;
            let table = |t: &[u8; 16]| _mm256_broadcastsi128_si256(_mm_loadu_si128(t.as_ptr().cast()));
            let lo = self.lo.each_ref().map(|t| table(t));
            let hi = self.hi.each_ref().map(|t| table(t));
            let low = _mm256_set1_epi8(15);
            let zero = _mm256_setzero_si256();
            let block = |p: usize| {
                let col = |i: usize| {
                    let v = _mm256_loadu_si256(data.as_ptr().add(p + i).cast());
                    let l = _mm256_shuffle_epi8(lo[i], _mm256_and_si256(v, low));
                    let h = _mm256_shuffle_epi8(hi[i], _mm256_and_si256(_mm256_srli_epi16::<4>(v), low));
                    _mm256_and_si256(l, h)
                };
                _mm256_and_si256(_mm256_and_si256(col(0), col(1)), _mm256_and_si256(col(2), col(3)))
            };
            // Each round reads data[p..p + 64 + WINDOW - 1].
            while !over && p + 64 + WINDOW - 1 <= data.len() {
                let (a, b) = (block(p), block(p + 32));
                let any = _mm256_or_si256(a, b);
                if _mm256_testz_si256(any, any) == 0 {
                    for (j, v) in [a, b].into_iter().enumerate() {
                        let mut words = [0u8; 32];
                        _mm256_storeu_si256(words.as_mut_ptr().cast(), v);
                        let mut m = !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(v, zero)) as u32);
                        while m != 0 && !over {
                            let i = m.trailing_zeros() as usize;
                            m &= m - 1;
                            over = hit(p + j * 32 + i, words[i]);
                        }
                    }
                }
                p += 64;
                // A match was found and no later place can hold an earlier one.
                over = over || hit(p, 0);
            }
        }
        while !over && p + WINDOW <= data.len() {
            let mut bits = 255;
            for i in 0..WINDOW {
                let b = data[p + i];
                bits &= self.lo[i][(b & 15) as usize] & self.hi[i][(b >> 4) as usize];
            }
            over = hit(p, bits);
            p += 1;
        }
        best.map(|(at, _, end)| bgrep_Submatch { start: at as u64, end: end as u64 })
    }

    #[inline(never)]
    pub fn find_exact(&self, data: &[u8], from: u64, needles: &std_Vec<std_Vec<u8>>, word: bool) -> Option<bgrep_Submatch> {
        self.find(data, from as usize, |k, at| {
            let w = &needles.items[k].items[..];
            let end = at + w.len();
            (data[at..].starts_with(w) && (!word || bgrep_word_ok(data, at as u64, end as u64))).then_some(end)
        })
    }

    #[inline(never)]
    pub fn find_folded(&self, data: &[u8], from: u64, needles: &[bgrep_FoldNeedle], word: bool) -> Option<bgrep_Submatch> {
        self.find(data, from as usize, |k, at| {
            let end = bgrep_uni_fold_end_at(data, at as u64, data.len() as u64, &needles[k].scalars.items[..]);
            (end != bgrep_NO_POS && (!word || bgrep_word_ok(data, at as u64, end))).then_some(end as usize)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares the scanner with trying every word at every place.
    #[test]
    fn same_as_trying_every_place() {
        let letters: Vec<char> = "дДᲁоОᲂсСшШ sSſ.".chars().collect();
        let mut seed = 7u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let (mut found, mut tables) = (0, 0);
        for round in 0..3000 {
            let mut text = |min: usize, n: usize| (0..min + next(n)).map(|_| letters[next(letters.len())]).collect::<String>();
            let words: Vec<String> = (0..2 + round % 7).map(|_| text(3, 3)).collect();
            let mut data = text(0, 200);
            if round % 2 == 0 { data += &words[round % words.len()] }
            data += &text(0, 90);
            let data = data.as_bytes();
            let from = next(20).min(data.len());

            let needles = std_Vec { items: words.iter().map(|w| std_Vec { items: w.as_bytes().to_vec() }).collect() };
            let folded: Vec<bgrep_FoldNeedle> = words.iter().map(|w| bgrep_build_fold_needle(w.as_bytes()).unwrap()).collect();
            let first = |end: &dyn Fn(usize, usize) -> u64| {
                (from..data.len()).find_map(|at| (0..words.len()).find_map(|k| {
                    let end = end(k, at);
                    (end != bgrep_NO_POS).then_some(bgrep_Submatch { start: at as u64, end })
                }))
            };
            if let Some(w) = Words::exact(&needles, false) {
                let want = first(&|k, at| if data[at..].starts_with(words[k].as_bytes()) { (at + words[k].len()) as u64 } else { bgrep_NO_POS });
                assert_eq!(w.find_exact(data, from as u64, &needles, false), want, "{words:?}");
                tables += 1;
            }
            if let Some(w) = Words::new(folded.iter().map(|f| f.window.as_ref())) {
                let want = first(&|k, at| bgrep_uni_fold_end_at(data, at as u64, data.len() as u64, &folded[k].scalars.items[..]));
                assert_eq!(w.find_folded(data, from as u64, &folded, false), want, "{words:?}");
                tables += 1;
                found += want.is_some() as usize;
            }
        }
        assert!(tables > 2000 && found > 500, "{tables} {found}");
    }
}
