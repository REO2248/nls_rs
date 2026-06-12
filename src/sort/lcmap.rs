use crate::error::{NlsError, NlsResult};
use crate::nls::sort::{SortGuid, SortTable};
use crate::sort::constants::*;
use crate::sort::keys::get_sortkey;
use crate::types::WideChar;

const C1_PUNCT: u16 = 0x0010;
const C2_OTHERNEUTRAL: u16 = 0x0000;
const C3_NONSPACING: u16 = 0x0001;
const C3_DIACRITIC: u16 = 0x0002;
const C3_SYMBOL: u16 = 0x0008;

pub fn lc_map_string(
    sort: &SortTable,
    sortid: &SortGuid,
    flags: u32,
    src: &[WideChar],
) -> NlsResult<Vec<WideChar>> {
    let mut case_table: Option<&[u16]> = None;
    if (flags & (LCMAP_LOWERCASE | LCMAP_UPPERCASE)) != 0 {
        let off = if (flags & LCMAP_LINGUISTIC_CASING) != 0 {
            sortid.casemap as usize
        } else {
            0
        };
        if off + 2 < sort.casemap.len() {
            let lower_off = sort.casemap[off + 1] as usize + off + 2;
            let upper_off = off + 2;
            case_table = Some(if (flags & LCMAP_LOWERCASE) != 0 {
                &sort.casemap[lower_off..]
            } else if lower_off <= sort.casemap.len() {
                &sort.casemap[upper_off..lower_off]
            } else {
                &sort.casemap[upper_off..]
            });
        }
    }

    let base_flags = flags
        & !(LCMAP_BYTEREV | LCMAP_LOWERCASE | LCMAP_UPPERCASE | LCMAP_LINGUISTIC_CASING);

    let mut out = match base_flags {
        LCMAP_SORTKEY => {
            let key = get_sortkey(sort, sortid, flags, src);
            return Ok(key.iter().map(|&b| b as WideChar).collect());
        }
        NORM_IGNORENONSPACE | NORM_IGNORESYMBOLS => map_remove_ignored(sort, flags, src),
        0 => {
            if let Some(table) = case_table {
                casemap_string(table, src)
            } else if (flags & LCMAP_BYTEREV) != 0 {
                src.to_vec()
            } else {
                return Err(NlsError::InvalidParameter);
            }
        }
        _ => return Err(NlsError::InvalidFlags(flags)),
    };

    if let Some(table) = case_table {
        out = casemap_string(table, &out);
    }
    if (flags & LCMAP_BYTEREV) != 0 {
        for ch in &mut out {
            *ch = ch.swap_bytes();
        }
    }
    Ok(out)
}

fn casemap_string(table: &[u16], src: &[WideChar]) -> Vec<WideChar> {
    if table.is_empty() {
        return src.to_vec();
    }
    src.iter().map(|&ch| casemap(table, ch)).collect()
}

fn casemap(table: &[u16], ch: WideChar) -> WideChar {
    if table.is_empty() {
        return ch;
    }
    let idx0 = (ch >> 8) as usize;
    if idx0 >= table.len() {
        return ascii_case_fallback(ch);
    }
    let l1 = table[idx0] as usize + ((ch >> 4) & 0x0f) as usize;
    if l1 >= table.len() {
        return ascii_case_fallback(ch);
    }
    let l2 = table[l1] as usize + (ch & 0x0f) as usize;
    if l2 >= table.len() {
        return ascii_case_fallback(ch);
    }
    ch.wrapping_add(table[l2])
}

fn ascii_case_fallback(ch: WideChar) -> WideChar {
    if (ch as u8).is_ascii_lowercase() {
        ch - (b'a' - b'A') as WideChar
    } else if (ch as u8).is_ascii_uppercase() {
        ch + (b'a' - b'A') as WideChar
    } else {
        ch
    }
}

fn map_remove_ignored(sort: &SortTable, flags: u32, src: &[WideChar]) -> Vec<WideChar> {
    let mut dst = Vec::new();
    for &ch in src {
        if (flags & NORM_IGNORESYMBOLS) != 0 {
            if (sort.get_char_type(1, ch) & C1_PUNCT) != 0 {
                continue;
            }
            if (sort.get_char_type(3, ch) & C3_SYMBOL) != 0 {
                continue;
            }
        }
        if (flags & NORM_IGNORENONSPACE) != 0 && nonspace_ignored(sort, ch) {
            continue;
        }
        dst.push(ch);
    }
    dst
}

fn nonspace_ignored(sort: &SortTable, ch: WideChar) -> bool {
    if sort.get_char_type(2, ch) != C2_OTHERNEUTRAL {
        return false;
    }
    let c3 = sort.get_char_type(3, ch);
    (c3 & (C3_NONSPACING | C3_DIACRITIC)) != 0
}
