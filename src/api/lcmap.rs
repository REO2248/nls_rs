use crate::error::NlsResult;
use crate::types::WideChar;

pub fn lc_map_string_ex(
    _flags: u32,
    src: &[WideChar],
) -> NlsResult<Vec<WideChar>> {
    Ok(src.to_vec())
}
