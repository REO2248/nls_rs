use crate::nls::casemap::CaseTable;
use crate::types::WideChar;

pub fn upcase_char(table: Option<&CaseTable>, ch: WideChar) -> WideChar {
    match table {
        Some(t) => t.upcase(ch),
        None => {
            if ch >= b'a' as WideChar && ch <= b'z' as WideChar {
                ch - (b'a' - b'A') as WideChar
            } else {
                ch
            }
        }
    }
}

pub fn downcase_char(table: Option<&CaseTable>, ch: WideChar) -> WideChar {
    match table {
        Some(t) => t.downcase(ch),
        None => {
            if ch >= b'A' as WideChar && ch <= b'Z' as WideChar {
                ch + (b'a' - b'A') as WideChar
            } else {
                ch
            }
        }
    }
}

pub fn case_map_string(
    table: Option<&CaseTable>,
    upper: bool,
    src: &[WideChar],
    dst: &mut [WideChar],
) -> usize {
    let n = src.len().min(dst.len());
    for i in 0..n {
        dst[i] = if upper {
            upcase_char(table, src[i])
        } else {
            downcase_char(table, src[i])
        };
    }
    n
}
