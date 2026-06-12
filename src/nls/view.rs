
#[inline]
pub(crate) fn byte_get(words: &[u16], word_off: u16, byte_idx: usize) -> u8 {
    let word_idx = word_off as usize + byte_idx / 2;
    let w = words.get(word_idx).copied().unwrap_or(0);
    if byte_idx.is_multiple_of(2) {
        w as u8
    } else {
        (w >> 8) as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DecompPair {
    pub src: u16,
    pub dst: u16,
}

#[inline]
pub(crate) fn decomp_pair_at(words: &[u16], pairs_base: usize, pair_idx: usize) -> DecompPair {
    let i = pairs_base + pair_idx * 2;
    DecompPair {
        src: words.get(i).copied().unwrap_or(0),
        dst: words.get(i + 1).copied().unwrap_or(0),
    }
}

#[inline]
pub(crate) fn decomp_pairs_count(words: &[u16], pairs_base: usize) -> usize {
    words.len().saturating_sub(pairs_base) / 2
}
