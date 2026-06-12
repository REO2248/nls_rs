use crate::error::{NlsError, NlsResult};
use crate::types::WideChar;

pub fn mb_to_wide_symbol(flags: u32, src: &[u8], dst: &mut [WideChar]) -> NlsResult<usize> {
    if flags != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    if dst.is_empty() {
        return Ok(src.len());
    }
    let len = src.len().min(dst.len());
    for i in 0..len {
        let c = src[i];
        dst[i] = if c < 0x20 {
            c as WideChar
        } else {
            c as WideChar + 0xf000
        };
    }
    if src.len() > len {
        return Err(NlsError::InsufficientBuffer { needed: src.len(), got: dst.len() });
    }
    Ok(len)
}

pub fn wide_to_mb_symbol(flags: u32, src: &[WideChar], dst: &mut [u8]) -> NlsResult<usize> {
    if flags != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    if dst.is_empty() {
        return Ok(src.len());
    }
    let len = src.len().min(dst.len());
    for i in 0..len {
        let ch = src[i];
        if ch < 0x20 {
            dst[i] = ch as u8;
        } else if (0xf020..0xf100).contains(&ch) {
            dst[i] = (ch - 0xf000) as u8;
        } else {
            return Err(NlsError::NoUnicodeTranslation);
        }
    }
    if src.len() > len {
        return Err(NlsError::InsufficientBuffer { needed: src.len(), got: dst.len() });
    }
    Ok(len)
}
