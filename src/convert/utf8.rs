use crate::error::{NlsError, NlsResult, NtStatus};
use crate::types::{get_utf16, WideChar};

const UTF8_TRAILING_BYTES: [u8; 128] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

const UTF8_MASK: [u8; 4] = [0x7f, 0x1f, 0x0f, 0x07];

fn decode_one(first: u8, rest: &mut &[u8]) -> u32 {
    if first < 0x80 {
        return first as u32;
    }
    let len = UTF8_TRAILING_BYTES[(first - 0x80) as usize] as usize;
    if len == 0 || rest.len() < len {
        *rest = &rest[rest.len()..];
        return u32::MAX;
    }
    let mut code = (first & UTF8_MASK[len]) as u32;
    let bytes = &rest[..len];
    *rest = &rest[len..];
    for &b in bytes {
        if (b & 0xc0) != 0x80 {
            return u32::MAX;
        }
        code = (code << 6) | (b & 0x3f) as u32;
    }
    if (0xd800..0xe000).contains(&code) || code >= 0x110000 {
        return u32::MAX;
    }
    code
}

pub fn mb_to_wide_utf8_size(src: &[u8]) -> (usize, NtStatus) {
    let mut len = 0;
    let mut status = NtStatus::Success;
    let mut i = 0;
    while i < src.len() {
        let first = src[i];
        i += 1;
        if first < 0x80 {
            len += 1;
            continue;
        }
        let mut rest = &src[i..];
        let cp = decode_one(first, &mut rest);
        i = src.len() - rest.len();
        if cp == u32::MAX {
            status = NtStatus::SomeNotMapped;
            len += 1;
        } else if cp > 0xffff {
            len += 2;
        } else {
            len += 1;
        }
    }
    (len, status)
}

pub fn mb_to_wide_utf8(
    src: &[u8],
    dst: &mut [WideChar],
    err_on_invalid: bool,
) -> NlsResult<(usize, NtStatus)> {
    let mut status = NtStatus::Success;
    let mut dst_i = 0;
    let mut i = 0;
    while i < src.len() {
        let first = src[i];
        i += 1;
        if first < 0x80 {
            if dst_i < dst.len() {
                dst[dst_i] = first as WideChar;
            }
            dst_i += 1;
            continue;
        }
        let mut rest = &src[i..];
        let cp = decode_one(first, &mut rest);
        i = src.len() - rest.len();

        if cp == u32::MAX {
            if err_on_invalid {
                return Err(NlsError::NoUnicodeTranslation);
            }
            if dst_i < dst.len() {
                dst[dst_i] = 0xfffd;
            }
            dst_i += 1;
            status = NtStatus::SomeNotMapped;
        } else if cp <= 0xffff {
            if dst_i < dst.len() {
                dst[dst_i] = cp as WideChar;
            }
            dst_i += 1;
        } else {
            let r = cp - 0x10000;
            if dst_i < dst.len() {
                dst[dst_i] = 0xd800 | ((r >> 10) as WideChar);
            }
            dst_i += 1;
            if dst_i < dst.len() {
                dst[dst_i] = 0xdc00 | ((r & 0x3ff) as WideChar);
            }
            dst_i += 1;
        }
    }
    if i < src.len() {
        status = NtStatus::BufferTooSmall;
    }
    Ok((dst_i, status))
}

pub fn wide_to_mb_utf8_size(src: &[WideChar]) -> (usize, NtStatus) {
    let mut len = 0;
    let mut status = NtStatus::Success;
    let mut i = 0;
    while i < src.len() {
        let ch = src[i];
        if ch < 0x80 {
            len += 1;
            i += 1;
        } else if ch < 0x800 {
            len += 2;
            i += 1;
        } else {
            let mut val = 0u32;
            let r = get_utf16(&src[i..], &mut val);
            if let Some(r) = r {
                if val < 0x10000 {
                    len += 3;
                } else {
                    len += 4;
                }
                i += r;
            } else {
                status = NtStatus::SomeNotMapped;
                len += 3;
                i += 1;
            }
        }
    }
    (len, status)
}

pub fn wide_to_mb_utf8(
    src: &[WideChar],
    dst: &mut [u8],
    err_on_invalid: bool,
) -> NlsResult<(usize, NtStatus)> {
    let mut status = NtStatus::Success;
    let mut dst_i = 0;
    let end = dst.len();
    let mut i = 0;
    while i < src.len() {
        let ch = src[i];
        if ch < 0x80 {
            if dst_i < end {
                dst[dst_i] = ch as u8;
            }
            dst_i += 1;
            i += 1;
            continue;
        }
        if ch < 0x800 {
            if dst_i + 2 > end && end > 0 {
                break;
            }
            if dst_i + 2 <= end {
                dst[dst_i] = 0xc0 | ((ch >> 6) as u8);
                dst[dst_i + 1] = 0x80 | ((ch & 0x3f) as u8);
            }
            dst_i += 2;
            i += 1;
            continue;
        }
        let mut val = 0u32;
        let r = get_utf16(&src[i..], &mut val);
        if r.is_none() {
            val = 0xfffd;
            status = NtStatus::SomeNotMapped;
            if err_on_invalid {
                return Err(NlsError::NoUnicodeTranslation);
            }
        }
        let r = r.unwrap_or(1);
        if val < 0x10000 {
            if dst_i + 3 > end && end > 0 {
                break;
            }
            if dst_i + 3 <= end {
                dst[dst_i] = 0xe0 | ((val >> 12) as u8);
                dst[dst_i + 1] = 0x80 | (((val >> 6) & 0x3f) as u8);
                dst[dst_i + 2] = 0x80 | ((val & 0x3f) as u8);
            }
            dst_i += 3;
        } else {
            if dst_i + 4 > end && end > 0 {
                break;
            }
            if dst_i + 4 <= end {
                dst[dst_i] = 0xf0 | ((val >> 18) as u8);
                dst[dst_i + 1] = 0x80 | (((val >> 12) & 0x3f) as u8);
                dst[dst_i + 2] = 0x80 | (((val >> 6) & 0x3f) as u8);
                dst[dst_i + 3] = 0x80 | ((val & 0x3f) as u8);
            }
            dst_i += 4;
        }
        i += r;
    }
    if i < src.len() {
        status = NtStatus::BufferTooSmall;
    }
    Ok((dst_i, status))
}
