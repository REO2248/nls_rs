use crate::error::NlsResult;
use crate::nls::loader::NlsLoader;
use crate::nls::normalize_nls::NormTable;
use crate::types::WideChar;

pub fn normalize_string_w(
    loader: &NlsLoader,
    form: u32,
    src: &[WideChar],
) -> NlsResult<Vec<WideChar>> {
    let compose = matches!(form, 1 | 5);
    let table = NormTable::load(loader, form)?;
    let mut dst = vec![0u16; src.len() * 2];
    let n = crate::convert::normalize::normalize_string(&table, compose, src, &mut dst)?;
    dst.truncate(n);
    Ok(dst)
}

pub fn is_normalized_string_w(
    loader: &NlsLoader,
    form: u32,
    src: &[WideChar],
) -> NlsResult<bool> {
    let compose = matches!(form, 1 | 5);
    let table = NormTable::load(loader, form)?;
    Ok(crate::convert::normalize::is_normalized_string(&table, compose, src))
}
