
use crate::convert::normalize::decompose_char_codepage;
use crate::error::{NlsError, NlsResult};
use crate::nls::codepage::CodePageTable;
use crate::nls::normalize_nls::NormTable;
use crate::types::WideChar;

fn next_mb_char(table: &CodePageTable, use_glyphs: bool, src: &[u8], src_i: usize) -> (WideChar, usize) {
    if let Some(off) = table.dbcs_lead_offset(src[src_i]) {
        if src_i + 1 < src.len() && src[src_i + 1] != 0 {
            return (table.dbcs_lookup(off, src[src_i + 1]), 2);
        }
        return (0xfffd, 1);
    }
    let map = table.mb_to_unicode_table(use_glyphs);
    (map[src[src_i] as usize], 1)
}

pub fn mb_to_wide_decompose(
    info: &NormTable,
    table: &CodePageTable,
    use_glyphs: bool,
    src: &[u8],
    dst: &mut [WideChar],
) -> NlsResult<usize> {
    if dst.is_empty() {
        return Ok(mb_to_wide_decompose_size(info, table, use_glyphs, src));
    }
    let mut dst_i = 0;
    let mut src_i = 0;
    while src_i < src.len() {
        let (ch, consumed) = next_mb_char(table, use_glyphs, src, src_i);
        src_i += consumed;
        let decomp = match decompose_char_codepage(info, ch) {
            None => continue,
            Some(parts) => parts,
        };
        if dst_i + decomp.len() > dst.len() {
            return Err(NlsError::InsufficientBuffer {
                needed: dst_i + decomp.len(),
                got: dst.len(),
            });
        }
        dst[dst_i..dst_i + decomp.len()].copy_from_slice(&decomp);
        dst_i += decomp.len();
    }
    Ok(dst_i)
}

pub fn mb_to_wide_decompose_size(
    info: &NormTable,
    table: &CodePageTable,
    use_glyphs: bool,
    src: &[u8],
) -> usize {
    let mut len = 0;
    let mut src_i = 0;
    while src_i < src.len() {
        let (ch, consumed) = next_mb_char(table, use_glyphs, src, src_i);
        src_i += consumed;
        if let Some(decomp) = decompose_char_codepage(info, ch) {
            len += decomp.len();
        }
    }
    len
}
