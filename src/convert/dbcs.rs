use crate::error::{NlsError, NlsResult};
use crate::nls::codepage::CodePageTable;
use crate::types::WideChar;

pub fn mb_to_wide_dbcs(
    table: &CodePageTable,
    use_glyphs: bool,
    src: &[u8],
    dst: &mut [WideChar],
) -> NlsResult<usize> {
    let map = table.mb_to_unicode_table(use_glyphs);
    if dst.is_empty() {
        let mut count = 0;
        let mut i = 0;
        while i < src.len() {
            if table.dbcs_lead_offset(src[i]).is_some() && i + 1 < src.len() && src[i + 1] != 0 {
                i += 2;
            } else {
                i += 1;
            }
            count += 1;
        }
        return Ok(count);
    }
    let mut dst_i = 0;
    let mut src_i = 0;
    while src_i < src.len() {
        if dst_i >= dst.len() {
            return Err(NlsError::InsufficientBuffer {
                needed: dst_i + 1,
                got: dst.len(),
            });
        }
        if let Some(off) = table.dbcs_lead_offset(src[src_i]) {
            if src_i + 1 < src.len() && src[src_i + 1] != 0 {
                dst[dst_i] = table.dbcs_lookup(off, src[src_i + 1]);
                src_i += 2;
            } else {
                dst[dst_i] = 0xfffd;
                src_i += 1;
            }
        } else {
            dst[dst_i] = map[src[src_i] as usize];
            src_i += 1;
        }
        dst_i += 1;
    }
    Ok(dst_i)
}

pub fn wide_to_mb_dbcs(
    table: &CodePageTable,
    src: &[WideChar],
    dst: &mut [u8],
) -> NlsResult<usize> {
    if dst.is_empty() {
        let mut count = 0;
        for &ch in src {
            let w = table.unicode_to_mb_word(ch);
            count += if w > 0xff { 2 } else { 1 };
        }
        return Ok(count);
    }
    let mut dst_i = 0;
    for &ch in src {
        let w = table.unicode_to_mb_word(ch);
        if w > 0xff {
            if dst_i + 2 > dst.len() {
                return Err(NlsError::InsufficientBuffer {
                    needed: dst_i + 2,
                    got: dst.len(),
                });
            }
            dst[dst_i] = (w >> 8) as u8;
            dst[dst_i + 1] = (w & 0xff) as u8;
            dst_i += 2;
        } else {
            if dst_i + 1 > dst.len() {
                return Err(NlsError::InsufficientBuffer {
                    needed: dst_i + 1,
                    got: dst.len(),
                });
            }
            dst[dst_i] = w as u8;
            dst_i += 1;
        }
    }
    Ok(dst_i)
}
