use crate::error::{NlsError, NlsResult};
use crate::types::WideChar;

const DIRECTLY_ENCODABLE: [u8; 123] = [
    1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1,
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0,
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];

const BASE64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_sextet(b: u8) -> Option<u8> {
    BASE64.iter().position(|&c| c == b).map(|p| p as u8)
}

#[inline]
fn encodable(ch: u16) -> bool {
    ch <= 0x7a && DIRECTLY_ENCODABLE.get(ch as usize).copied().unwrap_or(0) != 0
}

pub fn mb_to_wide_utf7(flags: u32, src: &[u8], dst: &mut [WideChar]) -> NlsResult<usize> {
    if flags != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    let mut pos = 0;
    let mut i = 0;
    while i < src.len() {
        let b = src[i];
        i += 1;
        if b == b'+' {
            if i >= src.len() {
                break;
            }
            if src[i] == b'-' {
                if pos < dst.len() {
                    dst[pos] = b'+' as WideChar;
                }
                pos += 1;
                i += 1;
                continue;
            }
            let mut bits = 0u32;
            let mut bit_count = 0u32;
            loop {
                if i >= src.len() {
                    break;
                }
                let sextet = src[i] as i8;
                if sextet == b'-' as i8 {
                    i += 1;
                    break;
                }
                if sextet < 0 {
                    break;
                }
                let decoded = match base64_sextet(sextet as u8) {
                    Some(d) => d,
                    None => break,
                };
                bits = (bits << 6) | decoded as u32;
                bit_count += 6;
                if bit_count >= 16 {
                    let ch = ((bits >> (bit_count - 16)) & 0xffff) as WideChar;
                    bit_count -= 16;
                    if pos < dst.len() {
                        dst[pos] = ch;
                    }
                    pos += 1;
                }
                i += 1;
            }
            continue;
        }
        if pos < dst.len() {
            dst[pos] = b as WideChar;
        }
        pos += 1;
    }
    if dst.is_empty() {
        return Ok(pos);
    }
    if pos > dst.len() {
        return Err(NlsError::InsufficientBuffer { needed: pos, got: dst.len() });
    }
    Ok(pos)
}

pub fn wide_to_mb_utf7(flags: u32, src: &[WideChar], dst: &mut [u8]) -> NlsResult<usize> {
    if flags != 0 {
        return Err(NlsError::InvalidFlags(flags));
    }
    let mut pos = 0;
    let mut i = 0;
    while i < src.len() {
        let ch = src[i];
        i += 1;
        if ch == b'+' as WideChar {
            if pos + 2 > dst.len() && !dst.is_empty() {
                return Err(NlsError::InsufficientBuffer { needed: pos + 2, got: dst.len() });
            }
            if !dst.is_empty() {
                dst[pos] = b'+';
                dst[pos + 1] = b'-';
            }
            pos += 2;
        } else if encodable(ch) {
            if pos + 1 > dst.len() && !dst.is_empty() {
                return Err(NlsError::InsufficientBuffer { needed: pos + 1, got: dst.len() });
            }
            if !dst.is_empty() {
                dst[pos] = ch as u8;
            }
            pos += 1;
        } else {
            if !dst.is_empty() {
                dst[pos] = b'+';
            }
            pos += 1;
            let mut offset = 0u32;
            let mut byte_pair = 0u32;
            while i <= src.len() {
                let cur = if i < src.len() { src[i] } else { break };
                if !encodable(cur) {
                    byte_pair = (byte_pair << 16) | cur as u32;
                    offset += 16;
                    while offset >= 6 {
                        offset -= 6;
                        let idx = ((byte_pair >> offset) & 0x3f) as usize;
                        if !dst.is_empty() {
                            if pos >= dst.len() {
                                return Err(NlsError::InsufficientBuffer { needed: pos + 1, got: dst.len() });
                            }
                            dst[pos] = BASE64[idx];
                        }
                        pos += 1;
                    }
                    i += 1;
                } else {
                    break;
                }
            }
            if offset > 0 {
                byte_pair <<= 6 - offset;
                if !dst.is_empty() {
                    if pos >= dst.len() {
                        return Err(NlsError::InsufficientBuffer { needed: pos + 2, got: dst.len() });
                    }
                    dst[pos] = BASE64[(byte_pair & 0x3f) as usize];
                    if pos + 1 >= dst.len() {
                        return Err(NlsError::InsufficientBuffer { needed: pos + 2, got: dst.len() });
                    }
                    dst[pos + 1] = b'-';
                }
                pos += 2;
            } else {
                if !dst.is_empty() && pos < dst.len() {
                    dst[pos] = b'-';
                }
                pos += 1;
            }
        }
    }
    if dst.is_empty() {
        return Ok(pos);
    }
    Ok(pos)
}
