use crate::error::{NlsError, NlsResult};
use crate::nls::codepage::CodePageTable;
use crate::nls::normalize_nls::NormTable;
use crate::types::{MB_COMPOSITE, MB_ERR_INVALID_CHARS, MB_PRECOMPOSED, MB_USEGLYPHCHARS, WideChar};

#[inline]
pub fn is_private_use_area_char(code: WideChar) -> bool {
    (0xe000..=0xf8ff).contains(&code)
}

pub fn check_invalid_chars(table: &CodePageTable, use_glyphs: bool, src: &[u8]) -> bool {
    let map = table.mb_to_unicode_table(use_glyphs);
    let mut i = 0;
    while i < src.len() {
        if let Some(off) = table.dbcs_lead_offset(src[i]) {
            if i + 1 >= src.len() {
                return true;
            }
            let ch = table.dbcs_lookup(off, src[i + 1]);
            if ch == 0xfffd && ((src[i] as u16) << 8 | src[i + 1] as u16) != 0 {
                return true;
            }
            if is_private_use_area_char(ch) {
                return true;
            }
            i += 2;
        } else {
            let ch = map[src[i] as usize];
            if ch == 0xfffd && src[i] != b'?' {
                return true;
            }
            if is_private_use_area_char(ch) {
                return true;
            }
            i += 1;
        }
    }
    false
}

pub fn mb_to_wide_codepage(
    table: &CodePageTable,
    _norm: Option<&NormTable>,
    flags: u32,
    src: &[u8],
    dst: &mut [WideChar],
) -> NlsResult<usize> {
    if flags & !(MB_PRECOMPOSED | MB_COMPOSITE | MB_USEGLYPHCHARS | MB_ERR_INVALID_CHARS) != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    let use_glyphs = (flags & MB_USEGLYPHCHARS) != 0 && table.has_glyphs();
    if (flags & MB_ERR_INVALID_CHARS) != 0 && check_invalid_chars(table, use_glyphs, src) {
        return Err(NlsError::NoUnicodeTranslation);
    }
    if table.is_dbcs {
        crate::convert::dbcs::mb_to_wide_dbcs(table, use_glyphs, src, dst)
    } else {
        crate::convert::sbcs::mb_to_wide_sbcs(table, use_glyphs, src, dst)
    }
}

pub fn wide_to_mb_codepage(
    table: &CodePageTable,
    _norm: Option<&NormTable>,
    flags: u32,
    src: &[WideChar],
    dst: &mut [u8],
    _defchar: Option<&[u8]>,
) -> NlsResult<(usize, bool)> {
    if flags != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    if table.is_dbcs {
        let n = crate::convert::dbcs::wide_to_mb_dbcs(table, src, dst)?;
        Ok((n, false))
    } else {
        let n = crate::convert::sbcs::wide_to_mb_sbcs(table, src, dst)?;
        Ok((n, false))
    }
}

pub fn mb_to_wide_utf8_flags(flags: u32, src: &[u8], dst: &mut [WideChar]) -> NlsResult<usize> {
    if flags & !(MB_PRECOMPOSED | MB_COMPOSITE | MB_USEGLYPHCHARS | MB_ERR_INVALID_CHARS) != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    let err = (flags & MB_ERR_INVALID_CHARS) != 0;
    let (n, status) = crate::convert::utf8::mb_to_wide_utf8(src, dst, err)?;
    if err && status == crate::error::NtStatus::SomeNotMapped {
        return Err(NlsError::NoUnicodeTranslation);
    }
    Ok(n)
}

pub fn wide_to_mb_utf8_flags_with_used(
    flags: u32,
    src: &[WideChar],
    dst: &mut [u8],
) -> NlsResult<(usize, bool)> {
    use crate::types::*;
    if flags & !(WC_DISCARDNS | WC_SEPCHARS | WC_DEFAULTCHAR | WC_ERR_INVALID_CHARS | WC_COMPOSITECHECK | WC_NO_BEST_FIT_CHARS) != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    let err = (flags & WC_ERR_INVALID_CHARS) != 0;
    let (n, status) = crate::convert::utf8::wide_to_mb_utf8(src, dst, err)?;
    if err && status == crate::error::NtStatus::SomeNotMapped {
        return Err(NlsError::NoUnicodeTranslation);
    }
    let used = status == crate::error::NtStatus::SomeNotMapped;
    Ok((n, used))
}
