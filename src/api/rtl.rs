use crate::error::NlsResult;
use crate::types::WideChar;

pub fn rtl_multibyte_to_unicode_n(
    src: &[u8],
    dst: &mut [WideChar],
) -> NlsResult<(usize, crate::error::NtStatus)> {
    let (n, st) = crate::convert::utf8::mb_to_wide_utf8(src, dst, false)?;
    Ok((n, st))
}

pub fn rtl_unicode_to_multibyte_n(
    src: &[WideChar],
    dst: &mut [u8],
) -> NlsResult<(usize, crate::error::NtStatus)> {
    let (n, st) = crate::convert::utf8::wide_to_mb_utf8(src, dst, false)?;
    Ok((n, st))
}
