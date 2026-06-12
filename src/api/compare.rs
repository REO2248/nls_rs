use crate::types::WideChar;

pub fn compare_string_ex_simple(
    sort: Option<&crate::nls::sort::SortTable>,
    locale: &str,
    flags: u32,
    str1: &[WideChar],
    str2: &[WideChar],
) -> i32 {
    crate::sort::compare::compare_string_ex_simple(sort, locale, flags, str1, str2)
}

pub fn compare_string_ordinal_api(
    str1: &[WideChar],
    str2: &[WideChar],
    case_insensitive: bool,
) -> i32 {
    crate::sort::compare::compare_string_ordinal_api(str1, str2, case_insensitive)
}
