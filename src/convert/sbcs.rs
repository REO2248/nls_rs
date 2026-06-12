use crate::error::{NlsError, NlsResult};
use crate::nls::codepage::CodePageTable;
use crate::types::WideChar;

pub fn mb_to_wide_sbcs(
    table: &CodePageTable,
    use_glyphs: bool,
    src: &[u8],
    dst: &mut [WideChar],
) -> NlsResult<usize> {
    let map = table.mb_to_unicode_table(use_glyphs);
    let needed = src.len();
    if dst.is_empty() {
        return Ok(needed);
    }
    if dst.len() < needed {
        let n = dst.len();
        for (d, &b) in dst.iter_mut().zip(src.iter().take(n)) {
            *d = map[b as usize];
        }
        return Err(NlsError::InsufficientBuffer { needed, got: n });
    }
    for (d, &b) in dst.iter_mut().zip(src.iter()) {
        *d = map[b as usize];
    }
    Ok(needed)
}

pub fn wide_to_mb_sbcs(
    table: &CodePageTable,
    src: &[WideChar],
    dst: &mut [u8],
) -> NlsResult<usize> {
    let needed = src.len();
    if dst.is_empty() {
        return Ok(needed);
    }
    if dst.len() < needed {
        let n = dst.len();
        for (d, &ch) in dst.iter_mut().zip(src.iter().take(n)) {
            *d = table.unicode_to_mb_byte(ch);
        }
        return Err(NlsError::InsufficientBuffer { needed, got: n });
    }
    for (d, &ch) in dst.iter_mut().zip(src.iter()) {
        *d = table.unicode_to_mb_byte(ch);
    }
    Ok(needed)
}
