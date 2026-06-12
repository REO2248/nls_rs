use crate::error::{NlsError, NlsResult};
use crate::nls::normalize_nls::NormTable;
use crate::nls::view::{byte_get, decomp_pair_at, decomp_pairs_count};
use crate::types::{get_utf16, is_high_surrogate, put_utf16, WideChar};

pub const HANGUL_SBASE: u32 = 0xac00;
pub const HANGUL_LBASE: u32 = 0x1100;
pub const HANGUL_VBASE: u32 = 0x1161;
pub const HANGUL_TBASE: u32 = 0x11a7;
pub const HANGUL_LCOUNT: u32 = 19;
pub const HANGUL_VCOUNT: u32 = 21;
pub const HANGUL_TCOUNT: u32 = 28;
pub const HANGUL_NCOUNT: u32 = HANGUL_VCOUNT * HANGUL_TCOUNT;
pub const HANGUL_SCOUNT: u32 = HANGUL_LCOUNT * HANGUL_NCOUNT;

fn rol(val: u8, count: u8) -> u8 {
    val.rotate_left(count.into())
}

fn get_char_props(info: &NormTable, ch: u32) -> u8 {
    let words = info.words();
    let off = byte_get(words, info.props_level1, (ch / 128) as usize);
    if off == 0 || off >= 0xfb {
        return rol(off, 5);
    }
    byte_get(words, info.props_level2, (off as usize - 1) * 128 + (ch % 128) as usize)
}

fn get_combining_class(info: &NormTable, c: u32) -> u8 {
    let class = get_char_props(info, c) & 0x3f;
    if class == 0x3f {
        0
    } else {
        byte_get(info.words(), info.classes, class as usize)
    }
}

pub fn normalize_string(
    info: &NormTable,
    compose: bool,
    src: &[WideChar],
    dst: &mut [WideChar],
) -> NlsResult<usize> {
    let mut tmp = vec![0u16; src.len() * (info.len_factor as usize).max(2)];
    let mut tmp_len = tmp.len() as i32;
    decompose_string(info, src, &mut tmp, &mut tmp_len)?;
    let tmp_len = tmp_len as usize;
    let out_len = if compose {
        compose_string(info, &mut tmp[..tmp_len])
    } else {
        tmp_len
    };
    if out_len > dst.len() {
        return Err(NlsError::InsufficientBuffer {
            needed: out_len,
            got: dst.len(),
        });
    }
    dst[..out_len].copy_from_slice(&tmp[..out_len]);
    Ok(out_len)
}

fn decompose_string(
    info: &NormTable,
    src: &[WideChar],
    dst: &mut [WideChar],
    dst_len: &mut i32,
) -> NlsResult<()> {
    let mut src_pos = 0;
    let mut dst_pos = 0;
    let max = *dst_len as usize;
    while src_pos < src.len() {
        let mut ch = 0u32;
        let len = get_utf16(&src[src_pos..], &mut ch).ok_or(NlsError::NoUnicodeTranslation)?;
        let decomp = decompose_scalar_owned(info, ch);
        let decomp_len = decomp.len();
        if decomp_len == 0 && ch != 0 {
            return Err(NlsError::NoUnicodeTranslation);
        }
        if dst_pos + decomp_len > max {
            *dst_len = ((src.len() - src_pos) * info.len_factor as usize) as i32;
            return Err(NlsError::InsufficientBuffer {
                needed: dst_pos + decomp_len,
                got: max,
            });
        }
        dst[dst_pos..dst_pos + decomp_len].copy_from_slice(&decomp);
        dst_pos += decomp_len;
        src_pos += len;
    }
    canonical_order_string(info, &mut dst[..dst_pos]);
    *dst_len = dst_pos as i32;
    Ok(())
}

fn decompose_scalar_owned(info: &NormTable, ch: u32) -> Vec<u16> {
    let props = get_char_props(info, ch);
    let mut out = [0u16; 8];
    if let Some(len) = get_decomposition_into(info, ch, props, &mut out, true) {
        if len == 0 {
            return Vec::new();
        }
        return out[..len].to_vec();
    }
    let mut default_out = [0u16; 2];
    let n = put_utf16(&mut default_out, ch);
    default_out[..n].to_vec()
}

fn get_decomposition_into(
    info: &NormTable,
    ch: u32,
    props: u8,
    out: &mut [WideChar; 8],
    hangul: bool,
) -> Option<usize> {
    let words = info.words();
    let n = put_utf16(&mut out[..3], ch);
    let default_len = n;
    if props == 0 || props == 0x7f {
        return Some(default_len);
    }
    if hangul && props == 0xff {
        if (HANGUL_SBASE..HANGUL_SBASE + HANGUL_SCOUNT).contains(&ch) {
            let sindex = ch - HANGUL_SBASE;
            let tindex = sindex % HANGUL_TCOUNT;
            out[0] = (HANGUL_LBASE + sindex / HANGUL_NCOUNT) as u16;
            out[1] = (HANGUL_VBASE + (sindex % HANGUL_NCOUNT) / HANGUL_TCOUNT) as u16;
            let len = if tindex != 0 {
                out[2] = (HANGUL_TBASE + tindex) as u16;
                3
            } else {
                2
            };
            return Some(len);
        }
        if (HANGUL_LBASE..HANGUL_LBASE + 0x100).contains(&ch)
            || (HANGUL_SBASE..HANGUL_SBASE + 0x2c00).contains(&ch)
        {
            return Some(default_len);
        }
        return None;
    }
    let hash_table = &words[info.decomp_hash as usize..];
    let hash = (ch % info.decomp_size as u32) as usize;
    if hash >= hash_table.len() {
        return Some(default_len);
    }
    let pos = hash_table[hash];
    if pos >> 13 != 0 {
        if props != 0xbf {
            return Some(default_len);
        }
        let start = info.decomp_seq as usize + (pos & 0x1fff) as usize;
        let len = (pos >> 13) as usize;
        if start + len > words.len() {
            return Some(default_len);
        }
        out[..len].copy_from_slice(&words[start..start + len]);
        return Some(len);
    }
    let pairs_base = info.decomp_map as usize;
    let pair_count = decomp_pairs_count(words, pairs_base);
    for p in pos as usize..pair_count {
        let pair = decomp_pair_at(words, pairs_base, p);
        if pair.src == ch as u16 {
            let dst_start = info.decomp_seq as usize + (pair.dst & 0x1fff) as usize;
            let len = (pair.dst >> 13) as usize;
            if dst_start + len <= words.len() {
                out[..len].copy_from_slice(&words[dst_start..dst_start + len]);
                return Some(len);
            }
            break;
        }
    }
    Some(default_len)
}

pub fn decompose_char_codepage(info: &NormTable, ch: u16) -> Option<Vec<u16>> {
    if ch == 0 {
        return Some(vec![0]);
    }
    let props = get_char_props(info, ch as u32);
    let mut buf = [0u16; 8];
    let n = put_utf16(&mut buf, ch as u32);
    if props == 0 || props == 0x7f {
        return Some(buf[..n].to_vec());
    }
    Some(vec![ch])
}

pub fn compose_codepage_chars(info: &NormTable, ch1: u16, ch2: u16) -> Option<u16> {
    compose_chars(info, ch1 as u32, ch2 as u32)
        .map(|c| if c >= 0x10000 { 0 } else { c as u16 })
        .filter(|&c| c != 0)
}

fn canonical_order_string(info: &NormTable, s: &mut [WideChar]) {
    let mut next = 0;
    let len = s.len();
    let mut i = 0;
    while i < len {
        let mut ch = 0u32;
        let r = get_utf16(&s[i..], &mut ch).unwrap_or(1);
        if i > 0 && get_combining_class(info, ch) == 0 {
            if i > next + 1 {
                canonical_order_substring(info, &mut s[next..i]);
            }
            next = i + r;
        }
        i += r;
    }
    if i > next + 1 {
        canonical_order_substring(info, &mut s[next..i]);
    }
}

fn canonical_order_substring(info: &NormTable, s: &mut [WideChar]) {
    let len = s.len();
    loop {
        let mut swapped = false;
        let mut i = 0;
        while i < len {
            let mut ch1 = 0u32;
            let len1 = get_utf16(&s[i..], &mut ch1).unwrap_or(1);
            if i + len1 >= len {
                break;
            }
            let mut ch2 = 0u32;
            let len2 = get_utf16(&s[i + len1..], &mut ch2).unwrap_or(1);
            if reorderable_pair(info, ch1, ch2) {
                let tmp: Vec<u16> = s[i..i + len1].to_vec();
                let right: Vec<u16> = s[i + len1..i + len1 + len2].to_vec();
                s[i..i + len2].copy_from_slice(&right);
                s[i + len2..i + len2 + len1].copy_from_slice(&tmp);
                swapped = true;
                if len2 >= len1 {
                    i = i.saturating_add(len2 - len1);
                }
            }
            i += len1;
        }
        if !swapped {
            break;
        }
    }
}

fn reorderable_pair(info: &NormTable, c1: u32, c2: u32) -> bool {
    let ccc1 = get_combining_class(info, c1);
    if ccc1 < 2 {
        return false;
    }
    let ccc2 = get_combining_class(info, c2);
    ccc2 != 0 && ccc1 > ccc2
}

fn compose_string(info: &NormTable, s: &mut [WideChar]) -> usize {
    let mut buf: Vec<u16> = s.to_vec();
    let mut i = 0;
    let mut start_ch = 0u32;
    let mut last_starter = buf.len();
    let mut prev_class = 0u8;

    while i < buf.len() {
        let mut ch = 0u32;
        let len = get_utf16(&buf[i..], &mut ch).unwrap_or(1);
        let class = get_combining_class(info, ch);
        let comp = if last_starter == buf.len() || (prev_class != 0 && prev_class >= class) {
            None
        } else {
            compose_hangul(start_ch, ch).or_else(|| compose_chars(info, start_ch, ch))
        };

        if let Some(comp) = comp {
            let mut composed = [0u16; 2];
            let comp_len = put_utf16(&mut composed, comp);
            buf.splice(
                last_starter..i + len,
                composed[..comp_len].iter().copied(),
            );
            let new_i = last_starter + comp_len;
            start_ch = comp;
            last_starter = new_i;
            i = new_i;
            prev_class = 0;
        } else {
            if class == 0 {
                last_starter = i;
                start_ch = ch;
            }
            prev_class = class;
            i += len;
        }
    }
    let out_len = buf.len().min(s.len());
    s[..out_len].copy_from_slice(&buf[..out_len]);
    out_len
}

fn compose_hangul(ch1: u32, ch2: u32) -> Option<u32> {
    if (HANGUL_LBASE..HANGUL_LBASE + HANGUL_LCOUNT).contains(&ch1) {
        let lindex = ch1 - HANGUL_LBASE;
        let vindex = ch2.wrapping_sub(HANGUL_VBASE);
        if vindex < HANGUL_VCOUNT {
            return Some(HANGUL_SBASE + (lindex * HANGUL_VCOUNT + vindex) * HANGUL_TCOUNT);
        }
    }
    if (HANGUL_SBASE..HANGUL_SBASE + HANGUL_SCOUNT).contains(&ch1) {
        let sindex = ch1 - HANGUL_SBASE;
        if sindex.is_multiple_of(HANGUL_TCOUNT) {
            let tindex = ch2.wrapping_sub(HANGUL_TBASE);
            if tindex > 0 && tindex < HANGUL_TCOUNT {
                return Some(ch1 + tindex);
            }
        }
    }
    None
}

fn compose_chars(info: &NormTable, ch1: u32, ch2: u32) -> Option<u32> {
    let words = info.words();
    let table = &words[info.comp_hash as usize..];
    let chars = &words[info.comp_seq as usize..];
    if info.comp_size as usize + 1 > table.len() {
        return None;
    }
    let hash = ((ch1 + 95 * ch2) % info.comp_size as u32) as usize;
    let start = table[hash] as usize;
    let end = table[hash + 1] as usize;
    let mut pos = start;
    while pos < end && pos < chars.len() {
        let mut ch = [0u32; 3];
        let mut idx = pos;
        for slot in &mut ch {
            if idx >= end || idx >= chars.len() {
                break;
            }
            if is_high_surrogate(chars[idx]) {
                if idx + 1 >= chars.len() || !crate::types::is_low_surrogate(chars[idx + 1]) {
                    return None;
                }
                *slot = 0x10000
                    + (((chars[idx] & 0x3ff) as u32) << 10)
                    + (chars[idx + 1] & 0x3ff) as u32;
                idx += 2;
            } else {
                *slot = chars[idx] as u32;
                idx += 1;
            }
        }
        if ch[0] == ch1 && ch[1] == ch2 {
            return Some(ch[2]);
        }
        pos = idx;
    }
    None
}

pub fn is_normalized_string(info: &NormTable, compose: bool, src: &[WideChar]) -> bool {
    let mut buf = vec![0u16; src.len() * 4];
    match normalize_string(info, compose, src, &mut buf) {
        Ok(n) => n == src.len() && buf[..n] == *src,
        Err(_) => false,
    }
}


