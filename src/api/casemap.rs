use crate::nls::casemap::CaseTable;
use crate::nls::loader::NlsLoader;
use crate::types::WideChar;

pub fn upcase_unicode_char(loader: &NlsLoader, ch: WideChar) -> WideChar {
    let table = CaseTable::load(loader).ok();
    crate::convert::casemap::upcase_char(table.as_deref(), ch)
}

pub fn downcase_unicode_char(loader: &NlsLoader, ch: WideChar) -> WideChar {
    let table = CaseTable::load(loader).ok();
    crate::convert::casemap::downcase_char(table.as_deref(), ch)
}

pub fn case_map_string_w(
    loader: &NlsLoader,
    upper: bool,
    src: &[WideChar],
) -> Vec<WideChar> {
    let table = CaseTable::load(loader).ok();
    let mut dst = vec![0u16; src.len()];
    let n = crate::convert::casemap::case_map_string(table.as_deref(), upper, src, &mut dst);
    dst.truncate(n);
    dst
}
