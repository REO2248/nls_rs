use crate::error::{NlsError, NlsResult};
use crate::nls::loader::NlsLoader;
use crate::nls::normalize_nls::NormTable;
use crate::types::{get_utf16, WideChar};

const BASE: u32 = 36;
const TMIN: u32 = 1;
const TMAX: u32 = 26;
const SKEW: u32 = 38;
const DAMP: u32 = 700;

pub const IDN_ALLOW_UNASSIGNED: u32 = 0x01;
pub const IDN_USE_STD3_ASCII_RULES: u32 = 0x02;

pub fn idn_to_nameprep_unicode(
    loader: &NlsLoader,
    flags: u32,
    src: &[WideChar],
) -> NlsResult<Vec<WideChar>> {
    let table = NormTable::load(loader, 13)?;
    idn_to_nameprep_unicode_with_table(loader, flags, src, &table)
}

fn idn_to_nameprep_unicode_with_table(
    _loader: &NlsLoader,
    flags: u32,
    src: &[WideChar],
    table: &NormTable,
) -> NlsResult<Vec<WideChar>> {
    if flags & !(IDN_ALLOW_UNASSIGNED | IDN_USE_STD3_ASCII_RULES) != 0 {
        return Err(NlsError::InvalidParameter);
    }

    let buf = if src.iter().all(|&c| c < 0x7f) {
        src.to_vec()
    } else {
        crate::api::normalize::normalize_string_w(_loader, 13, src)?
    };

    if check_invalid_chars(table, flags, &buf) {
        return Err(NlsError::NoUnicodeTranslation);
    }
    validate_nameprep_labels(flags, &buf)?;
    Ok(buf)
}

fn check_invalid_chars(table: &NormTable, flags: u32, buffer: &[WideChar]) -> bool {
    let _words = table.words();
    let mut i = 0;
    while i < buffer.len() {
        let ch = buffer[i];
        if ch == 0 {
            break;
        }
        match ch {
            0x200c | 0x200d => {
                if i == 0 || get_combining_class_for_idn(table, buffer[i - 1] as u32) != 9 {
                    return true;
                }
            }
            0x2260 | 0x226e | 0x226f if (flags & IDN_USE_STD3_ASCII_RULES) != 0 => return true,
            _ => {}
        }
        let props = get_char_props_for_idn(table, ch as u32);
        match props {
            0xbf => return true,
            0xff => {
                let c = ch as u32;
                if !(0xac00..0xac00 + 0x2c00).contains(&c) {
                    return true;
                }
            }
            0x7f if (flags & IDN_ALLOW_UNASSIGNED) == 0 => return true,
            _ => {}
        }
        i += 1;
    }
    false
}

fn validate_nameprep_labels(flags: u32, buf: &[WideChar]) -> NlsResult<()> {
    let mut start = 0;
    let mut i = 0;
    while i < buf.len() {
        let mut ch = 0u32;
        let len = get_utf16(&buf[i..], &mut ch).unwrap_or(1);
        if ch == 0 {
            break;
        }
        if ch == '.' as u32 {
            if start == i {
                return Err(NlsError::NoUnicodeTranslation);
            }
            if i - start > 63 {
                return Err(NlsError::NoUnicodeTranslation);
            }
            if (flags & IDN_USE_STD3_ASCII_RULES) != 0 {
                let prev = buf.get(i.saturating_sub(1)).copied().unwrap_or(0);
                let first = buf.get(start).copied().unwrap_or(0);
                if first == b'-' as u16 || prev == b'-' as u16 {
                    return Err(NlsError::NoUnicodeTranslation);
                }
            }
            start = i + len;
            i += len;
            continue;
        }
        if (flags & IDN_USE_STD3_ASCII_RULES) != 0 {
            let c = ch as u16;
            let ok = (c >= b'a' as u16 && c <= b'z' as u16)
                || (c >= b'A' as u16 && c <= b'Z' as u16)
                || (c >= b'0' as u16 && c <= b'9' as u16)
                || c == b'-' as u16;
            if !ok {
                return Err(NlsError::NoUnicodeTranslation);
            }
        }
        i += len;
    }
    if i == 0 || i - start > 63 {
        return Err(NlsError::NoUnicodeTranslation);
    }
    Ok(())
}

pub fn idn_to_ascii(loader: &NlsLoader, flags: u32, src: &[WideChar]) -> NlsResult<String> {
    let table = NormTable::load(loader, 13)?;
    let norm = idn_to_nameprep_unicode_with_table(loader, flags, src, &table)?;
    let mut out = String::new();
    let mut start = 0;
    while start < norm.len() {
        let mut end = start;
        while end < norm.len() && norm[end] != 0 && norm[end] != '.' as u16 {
            end += 1;
        }
        encode_label(&norm[start..end], flags, &table, &mut out)?;
        if end < norm.len() && norm[end] == '.' as u16 {
            out.push('.');
            end += 1;
        }
        start = end;
        if norm.get(start) == Some(&0) {
            break;
        }
    }
    Ok(out)
}

fn encode_label(
    label: &[WideChar],
    flags: u32,
    table: &NormTable,
    out: &mut String,
) -> NlsResult<()> {
    if label.len() >= 4 && label[2] == b'-' as u16 && label[3] == b'-' as u16 {
        return Err(NlsError::NoUnicodeTranslation);
    }

    let mut ascii_count = 0;
    for &c in label {
        if c < 0x80 {
            ascii_count += 1;
        }
    }
    if ascii_count == label.len() {
        for &c in label {
            out.push(c as u8 as char);
        }
        return Ok(());
    }

    out.push_str("xn--");
    for &c in label {
        if c < 0x80 {
            out.push(c as u8 as char);
        }
    }
    if ascii_count > 0 {
        out.push('-');
    }

    if check_invalid_chars(table, flags, label) {
        return Err(NlsError::NoUnicodeTranslation);
    }

    let buffer: Vec<u32> = label.iter().map(|&c| c as u32).collect();
    let mut n = 128u32;
    let mut delta = 0u32;
    let mut bias = 72u32;
    let mut h = ascii_count;

    while h < buffer.len() {
        let m = *buffer.iter().filter(|&&c| c >= n).min().unwrap_or(&0x10ffff);
        delta += (m - n) * (h as u32 + 1);
        n = m;
        for &c in &buffer {
            if c < n {
                delta += 1;
            } else if c == n {
                let mut q = delta;
                let mut k = BASE;
                loop {
                    let t = if k <= bias {
                        TMIN
                    } else if k >= bias + TMAX {
                        TMAX
                    } else {
                        k - bias
                    };
                    if q < t {
                        break;
                    }
                    let disp = t + ((q - t) % (BASE - t));
                    out.push(if disp <= 25 {
                        (b'a' + disp as u8) as char
                    } else {
                        (b'0' + (disp - 26) as u8) as char
                    });
                    q = (q - t) / (BASE - t);
                    k += BASE;
                }
                out.push(if q <= 25 {
                    (b'a' + q as u8) as char
                } else {
                    (b'0' + (q - 26) as u8) as char
                });
                bias = adapt(delta, h as u32 + 1, h == ascii_count);
                delta = 0;
                h += 1;
            }
        }
        delta += 1;
        n += 1;
    }
    if out.len() - out.rfind("xn--").unwrap_or(0) - 4 > 63 {
        return Err(NlsError::NoUnicodeTranslation);
    }
    Ok(())
}

fn adapt(delta: u32, numpoints: u32, first: bool) -> u32 {
    let mut d = if first { delta / DAMP } else { delta / 2 };
    d += d / numpoints;
    let mut k = 0u32;
    while d > ((BASE - TMIN) * TMAX) / 2 {
        d /= BASE - TMIN;
        k += BASE;
    }
    k + ((BASE - TMIN + 1) * d) / (d + SKEW)
}

pub fn idn_to_unicode(_loader: &NlsLoader, src: &str) -> NlsResult<Vec<WideChar>> {
    let mut out: Vec<u16> = Vec::new();
    for label in src.split('.') {
        if !out.is_empty() {
            out.push('.' as u16);
        }
        if let Some(puny) = label.strip_prefix("xn--") {
            decode_label(puny, &mut out)?;
        } else {
            out.extend(label.encode_utf16());
        }
    }
    Ok(out)
}

fn decode_label(label: &str, out: &mut Vec<u16>) -> NlsResult<()> {
    let delim = label.rfind('-').map(|i| i + 1).unwrap_or(0);
    for ch in label[..delim.saturating_sub(1)].chars() {
        out.push(ch as u16);
    }

    let mut n = 128u32;
    let mut i = 0u32;
    let mut bias = 72u32;
    let mut idx = delim;

    while idx < label.len() {
        let oldi = i;
        let mut w = 1u32;
        let mut k = BASE;
        loop {
            if idx >= label.len() {
                return Err(NlsError::NoUnicodeTranslation);
            }
            let c = label.as_bytes()[idx];
            idx += 1;
            let digit = if c.is_ascii_lowercase() {
                c - b'a'
            } else if c.is_ascii_digit() {
                c - b'0' + 26
            } else {
                return Err(NlsError::NoUnicodeTranslation);
            } as u32;
            i += digit * w;
            let t = if k <= bias {
                TMIN
            } else if k >= bias + TMAX {
                TMAX
            } else {
                k - bias
            };
            if digit < t {
                break;
            }
            w *= BASE - t;
            k += BASE;
        }
        bias = adapt(i - oldi, out.len() as u32 - delim as u32 + 1, oldi == 0);
        n += i / (out.len() as u32 - delim as u32 + 1);
        i %= out.len() as u32 - delim as u32 + 1;
        out.insert(delim + i as usize, n as u16);
        i += 1;
    }
    Ok(())
}

fn get_char_props_for_idn(info: &NormTable, ch: u32) -> u8 {
    let words = info.words();
    if info.props_level1 == 0 || words.is_empty() {
        return 0;
    }
    let idx = (ch / 128) as usize;
    let off = words.get(info.props_level1 as usize + idx).copied().unwrap_or(0) as u8;
    if off == 0 || off >= 0xfb {
        return off.rotate_left(5);
    }
    words.get(info.props_level2 as usize + (off as usize - 1) * 128 + (ch % 128) as usize)
        .copied()
        .unwrap_or(0) as u8
}

fn get_combining_class_for_idn(info: &NormTable, ch: u32) -> u8 {
    let class = get_char_props_for_idn(info, ch) & 0x3f;
    if class == 0x3f {
        0
    } else {
        info.words().get(info.classes as usize + class as usize).copied().unwrap_or(0) as u8
    }
}
