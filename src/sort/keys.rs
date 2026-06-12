
use crate::nls::sort::{CharWeights, SortGuid, SortTable};
use crate::sort::constants::*;

pub(crate) struct SortKey {
    pub buf: Vec<u8>,
    max: usize,
}

impl SortKey {
    pub(crate) fn new(max: usize) -> Self {
        Self { buf: Vec::new(), max }
    }
    pub(crate) fn append(&mut self, val: u8) {
        if self.buf.len() < self.max {
            self.buf.push(val);
        }
    }
    pub(crate) fn reverse(&mut self) {
        self.buf.reverse();
    }
    pub(crate) fn compare(&self, other: &Self, shorter_wins: bool) -> i32 {
        let len = self.buf.len().min(other.buf.len());
        for i in 0..len {
            let d = self.buf[i] as i32 - other.buf[i] as i32;
            if d != 0 {
                return d;
            }
        }
        if shorter_wins {
            (other.buf.len() as i32) - (self.buf.len() as i32)
        } else {
            (self.buf.len() as i32) - (other.buf.len() as i32)
        }
    }
}

pub struct SortKeyState {
    pub(crate) key_primary: SortKey,
    pub(crate) key_diacritic: SortKey,
    pub(crate) key_case: SortKey,
    pub(crate) key_special: SortKey,
    pub(crate) key_extra: [SortKey; 4],
    pub primary_pos: usize,
}

impl SortKeyState {
    pub fn init(flags: u32, srclen: usize, primary_buf: Vec<u8>, primary_size: usize) -> Self {
        let mut s = Self {
            key_primary: SortKey::new(srclen * 8),
            key_diacritic: SortKey::new(0),
            key_case: SortKey::new(srclen * 3),
            key_special: SortKey::new(srclen * 4),
            key_extra: [SortKey::new(0), SortKey::new(0), SortKey::new(srclen), SortKey::new(srclen)],
            primary_pos: 0,
        };
        s.key_primary.buf = primary_buf;
        s.key_primary.max = primary_size.min(srclen * 8);
        if (flags & NORM_IGNORENONSPACE) == 0 {
            s.key_diacritic = SortKey::new(srclen * 3);
            s.key_diacritic.max = 128;
            s.key_extra[0] = SortKey::new(srclen);
            s.key_extra[1] = SortKey::new(srclen);
        }
        s
    }

    pub fn key_primary_buf_len(&self) -> usize {
        self.key_primary.buf.len()
    }

    pub fn key_primary_buf_is_empty(&self) -> bool {
        self.key_primary.buf.is_empty()
    }

    pub fn key_primary_buf_matches(&self, other: &Self, at: usize) -> bool {
        let len = self.key_primary.buf.len();
        self.key_primary.buf[..len] == other.key_primary.buf[at..at + len]
    }

    pub fn advance_primary(&mut self, n: usize) {
        self.primary_pos += n;
    }

    pub fn clear_primary(&mut self) {
        self.key_primary.buf.clear();
    }

    pub fn key_diacritic_compare(&self, other: &Self) -> i32 {
        self.key_diacritic.compare(&other.key_diacritic, false)
    }

    pub fn key_case_compare(&self, other: &Self) -> i32 {
        self.key_case.compare(&other.key_case, false)
    }

    pub fn key_extra_compare(&self, other: &Self, idx: usize) -> i32 {
        self.key_extra[idx].compare(&other.key_extra[idx], idx != 1)
    }

    pub fn key_extra_buf_is_empty(&self, idx: usize) -> bool {
        self.key_extra[idx].buf.is_empty()
    }

    pub fn key_special_compare(&self, other: &Self) -> i32 {
        self.key_special.compare(&other.key_special, false)
    }

    pub fn reverse_diacritic(&mut self) {
        self.key_diacritic.reverse();
    }

    pub fn truncate_trailing_diacritic(&mut self, threshold: u8) {
        let mut i = self.key_diacritic.buf.len();
        while i > 0 && self.key_diacritic.buf[i - 1] <= threshold {
            i -= 1;
        }
        self.key_diacritic.buf.truncate(i);
    }

    pub fn truncate_trailing_case(&mut self, threshold: u8) {
        let mut i = self.key_case.buf.len();
        while i > 0 && self.key_case.buf[i - 1] <= threshold {
            i -= 1;
        }
        self.key_case.buf.truncate(i);
    }
}

fn append_normal_weights(
    sortid: &SortGuid,
    key_primary: &mut SortKey,
    key_diacritic: &mut SortKey,
    key_case: &mut SortKey,
    weights: CharWeights,
    flags: u32,
) {
    key_primary.append(weights.script());
    key_primary.append(weights.primary());
    if (weights.script() >= SCRIPT_PUA_FIRST && weights.script() <= SCRIPT_PUA_LAST)
        || ((sortid.flags & FLAG_HAS_3_BYTE_WEIGHTS) != 0
            && weights.script() >= SCRIPT_CJK_FIRST
            && weights.script() <= SCRIPT_CJK_LAST)
    {
        key_primary.append(weights.diacritic());
        key_case.append(weights.case());
        return;
    }
    let mut w = weights;
    if weights.script() <= SCRIPT_ARABIC && weights.script() != SCRIPT_HEBREW {
        if (flags & LINGUISTIC_IGNOREDIACRITIC) != 0 {
            w = w.with_diacritic(2);
        }
        if (flags & LINGUISTIC_IGNORECASE) != 0 {
            w = w.with_case(2);
        }
    }
    key_diacritic.append(w.diacritic());
    key_case.append(w.case());
}

fn append_nonspace_weights(key: &mut SortKey, weights: CharWeights, flags: u32) {
    let mut d = weights.diacritic();
    if (flags & LINGUISTIC_IGNOREDIACRITIC) != 0 {
        d = 2;
    }
    if !key.buf.is_empty() {
        let last = key.buf.len() - 1;
        key.buf[last] = key.buf[last].saturating_add(d);
    } else {
        key.append(d);
    }
}

fn append_expansion_weights(
    sortid: &SortGuid,
    key_primary: &mut SortKey,
    key_diacritic: &mut SortKey,
    key_case: &mut SortKey,
    weights: CharWeights,
    flags: u32,
    is_compare: bool,
) {
    if is_compare {
        if weights.script() == SCRIPT_UNSORTABLE {
            return;
        }
        if weights.script() == SCRIPT_NONSPACE_MARK {
            append_nonspace_weights(key_diacritic, weights, flags);
            return;
        }
    }
    append_normal_weights(sortid, key_primary, key_diacritic, key_case, weights, flags);
}

fn get_digit_zero_char(ch: u16) -> u16 {
    const ZEROES: [u16; 28] = [
        0x0030, 0x0660, 0x06f0, 0x0966, 0x09e6, 0x0a66, 0x0ae6, 0x0b66, 0x0be6, 0x0c66, 0x0ce6,
        0x0d66, 0x0e50, 0x0ed0, 0x0f20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x1bb0, 0x1c40,
        0x1c50, 0xa620, 0xa8d0, 0xa900, 0xaa50, 0xff10,
    ];
    for &z in &ZEROES {
        if ch >= z && ch <= z + 9 {
            return z;
        }
    }
    0
}

fn append_digit_weights(key: &mut SortKey, src: &[u16]) -> Option<usize> {
    let zero = get_digit_zero_char(src[0]);
    if zero == 0 {
        return None;
    }
    let mut values = [0u8; 19];
    values[0] = (src[0] - zero) as u8;
    let mut len = 1;
    while len < values.len() && len < src.len() {
        if src[len] < zero || src[len] > zero + 9 {
            break;
        }
        values[len] = (src[len] - zero) as u8;
        len += 1;
    }
    let mut lzero = 0;
    while lzero < len && values[lzero] == 0 {
        lzero += 1;
    }
    key.append(SCRIPT_DIGIT);
    key.append(2);
    key.append(2 + (len - lzero) as u8);
    let mut val = 2u8;
    for (i, &v) in values.iter().enumerate().take(len).skip(lzero) {
        if (len - i) % 2 != 0 {
            key.append((val << 4) + v + 2);
        } else {
            val = v + 2;
        }
    }
    key.append(0xfe - lzero as u8);
    Some(len - 1)
}

fn resolve_except(sortid: &SortGuid, flags: u32) -> u32 {
    let mut except = sortid.except;
    if (flags & NORM_LINGUISTIC_CASING) != 0 && except != 0 && sortid.ling_except != 0 {
        except = sortid.ling_except;
    }
    except
}

fn case_mask_for(flags: u32) -> u8 {
    let mut mask = 0x3fu8;
    if (flags & NORM_IGNORECASE) != 0 {
        mask &= !(CASE_UPPER | CASE_SUBSCRIPT);
    }
    if (flags & NORM_IGNOREWIDTH) != 0 {
        mask &= !CASE_FULLWIDTH;
    }
    if (flags & NORM_IGNOREKANATYPE) != 0 {
        mask &= !CASE_KATAKANA;
    }
    mask
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn append_weights(
    sort: &SortTable,
    sortid: &SortGuid,
    flags: u32,
    src: &[u16],
    pos: usize,
    case_mask: u8,
    except: u32,
    compr_tables: &mut [Option<usize>; 8],
    s: &mut SortKeyState,
    is_compare: bool,
) -> usize {
    let mut weights = sort.get_char_weights(src[pos], except);
    weights = weights.with_case(weights.case() & case_mask);
    let mut ret = 1;

    match weights.script() {
        SCRIPT_UNSORTABLE => {}
        SCRIPT_NONSPACE_MARK => {
            append_nonspace_weights(&mut s.key_diacritic, weights, flags);
        }
        SCRIPT_EXPANSION => {
            let exp_idx = ((weights.val() >> 16) & 0xffff) as usize;
            if let Some(exp) = sort.expansions.get(exp_idx) {
                let w1 = sort.get_char_weights(exp[0], except).with_case(case_mask);
                append_expansion_weights(sortid, &mut s.key_primary, &mut s.key_diacritic, &mut s.key_case, w1, flags, is_compare);
                let w2 = sort.get_char_weights(exp[1], except).with_case(case_mask);
                append_expansion_weights(sortid, &mut s.key_primary, &mut s.key_diacritic, &mut s.key_case, w2, flags, is_compare);
            }
        }
        SCRIPT_DIGIT => {
            if (flags & SORT_DIGITSASNUMBERS) != 0
                && let Some(extra) = append_digit_weights(&mut s.key_primary, &src[pos..]) {
                    ret += extra;
                    s.key_diacritic.append(weights.diacritic());
                    s.key_case.append(weights.case());
                    return ret;
                }
            append_normal_weights(sortid, &mut s.key_primary, &mut s.key_diacritic, &mut s.key_case, weights, flags);
        }
        _ => {
            append_normal_weights(sortid, &mut s.key_primary, &mut s.key_diacritic, &mut s.key_case, weights, flags);
        }
    }
    let _ = (compr_tables, sortid);
    ret
}

fn remove_unneeded_weights(sortid: &SortGuid, s: &mut SortKeyState) -> bool {
    if (sortid.flags & FLAG_REVERSEDIACRITICS) != 0 {
        s.key_diacritic.reverse();
    }
    let mut i = s.key_diacritic.buf.len();
    while i > 0 && s.key_diacritic.buf[i - 1] <= 2 {
        i -= 1;
    }
    s.key_diacritic.buf.truncate(i);
    i = s.key_case.buf.len();
    while i > 0 && s.key_case.buf[i - 1] <= 2 {
        i -= 1;
    }
    s.key_case.buf.truncate(i);
    !s.key_extra[2].buf.is_empty()
}

fn put_sortkey(dst: &mut [u8], pos: usize, key: &SortKey, terminator: u8) -> usize {
    let p = pos;
    if dst.len() > p + key.buf.len() {
        dst[p..p + key.buf.len()].copy_from_slice(&key.buf);
        dst[p + key.buf.len()] = terminator;
    }
    p + key.buf.len() + 1
}

pub fn get_sortkey(
    sort: &SortTable,
    sortid: &SortGuid,
    flags: u32,
    src: &[u16],
) -> Vec<u8> {
    let except = resolve_except(sortid, flags);
    let case_mask = case_mask_for(flags);
    let mut compr_tables: [Option<usize>; 8] = [None; 8];
    let mut s = SortKeyState::init(flags, src.len(), Vec::with_capacity(256), 256);
    let mut pos = 0;
    while pos < src.len() {
        pos += append_weights(sort, sortid, flags, src, pos, case_mask, except, &mut compr_tables, &mut s, false);
    }
    let have_extra = remove_unneeded_weights(sortid, &mut s);
    let mut dst = vec![0u8; 4096];
    let mut ret = 0;
    ret = put_sortkey(&mut dst, ret, &s.key_primary, 0x01);
    ret = put_sortkey(&mut dst, ret, &s.key_diacritic, 0x01);
    ret = put_sortkey(&mut dst, ret, &s.key_case, 0x01);
    if have_extra {
        ret = put_sortkey(&mut dst, ret, &s.key_extra[0], 0xff);
        ret = put_sortkey(&mut dst, ret, &s.key_extra[1], 0x02);
        ret = put_sortkey(&mut dst, ret, &s.key_extra[2], 0xff);
        ret = put_sortkey(&mut dst, ret, &s.key_extra[3], 0xff);
    }
    if dst.len() > ret {
        dst[ret] = 0x01;
    }
    ret += 1;
    ret = put_sortkey(&mut dst, ret, &s.key_special, 0);
    dst.truncate(ret);
    dst
}

pub fn compare_string(
    sort: &SortTable,
    sortid: &SortGuid,
    flags: u32,
    src1: &[u16],
    src2: &[u16],
) -> i32 {
    let except = resolve_except(sortid, flags);
    let case_mask = case_mask_for(flags);
    let mut compr_tables: [Option<usize>; 8] = [None; 8];
    let mut s1 = SortKeyState::init(flags, src1.len(), Vec::with_capacity(32), 32);
    let mut s2 = SortKeyState::init(flags, src2.len(), Vec::with_capacity(32), 32);
    let mut pos1 = 0;
    let mut pos2 = 0;
    loop {
        while pos1 < src1.len() && s1.key_primary.buf.is_empty() {
            pos1 += append_weights(sort, sortid, flags, src1, pos1, case_mask, except, &mut compr_tables, &mut s1, true);
        }
        while pos2 < src2.len() && s2.key_primary.buf.is_empty() {
            pos2 += append_weights(sort, sortid, flags, src2, pos2, case_mask, except, &mut compr_tables, &mut s2, true);
        }
        let len = s1.key_primary.buf.len().min(s2.key_primary.buf.len());
        if len == 0 {
            break;
        }
        for i in 0..len {
            let d = s1.key_primary.buf[i] as i32 - s2.key_primary.buf[i] as i32;
            if d != 0 {
                return d;
            }
        }
        s1.key_primary.buf.drain(0..len);
        s2.key_primary.buf.drain(0..len);
        s1.primary_pos += len;
        s2.primary_pos += len;
    }
    let mut ret = (s1.key_primary.buf.len() as i32) - (s2.key_primary.buf.len() as i32);
    if ret != 0 {
        return ret;
    }
    let have_extra1 = remove_unneeded_weights(sortid, &mut s1);
    let have_extra2 = remove_unneeded_weights(sortid, &mut s2);
    ret = s1.key_diacritic.compare(&s2.key_diacritic, false);
    if ret != 0 {
        return ret;
    }
    ret = s1.key_case.compare(&s2.key_case, false);
    if ret != 0 {
        return ret;
    }
    if have_extra1 && have_extra2 {
        for i in 0..4 {
            ret = s1.key_extra[i].compare(&s2.key_extra[i], i != 1);
            if ret != 0 {
                return ret;
            }
        }
    }
    s1.key_special.compare(&s2.key_special, false)
}
