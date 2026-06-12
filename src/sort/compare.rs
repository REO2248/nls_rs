use crate::nls::sort::{SortTable, SortGuid};
use crate::sort::constants::*;
use crate::sort::keys::{compare_string, get_sortkey, SortKeyState, append_weights as append_w};
use crate::types::{CSTR_EQUAL, CSTR_GREATER_THAN, CSTR_LESS_THAN, WideChar};

const COMPARE_SUPPORTED_FLAGS: u32 = NORM_IGNORECASE
    | NORM_IGNORENONSPACE
    | NORM_IGNORESYMBOLS
    | SORT_STRINGSORT
    | NORM_IGNOREKANATYPE
    | NORM_IGNOREWIDTH
    | NORM_LINGUISTIC_CASING
    | LINGUISTIC_IGNORECASE
    | LINGUISTIC_IGNOREDIACRITIC
    | SORT_DIGITSASNUMBERS
    | NORM_DIACRITICS_EXTENSION;

fn validate_compare_flags(flags: u32) -> Result<(), crate::error::NlsError> {
    if flags & !COMPARE_SUPPORTED_FLAGS != 0 {
        Err(crate::error::NlsError::InvalidFlags(flags))
    } else {
        Ok(())
    }
}

fn map_compare_result(ret: i32) -> i32 {
    if ret < 0 {
        CSTR_LESS_THAN
    } else if ret > 0 {
        CSTR_GREATER_THAN
    } else {
        CSTR_EQUAL
    }
}

pub fn compare_string_ex_simple(
    sort: Option<&SortTable>,
    _locale: &str,
    flags: u32,
    str1: &[WideChar],
    str2: &[WideChar],
) -> i32 {
    if let Some(table) = sort
        && let Some(sortid) = table.default_guid() {
            return map_compare_result(compare_string(table, sortid, flags, str1, str2));
        }
    crate::nls::sort::compare_string_ordinal(str1, str2, (flags & NORM_IGNORECASE) != 0)
}

pub fn compare_string_ex_with_ctx(
    sort: Option<&SortTable>,
    locale: &str,
    flags: u32,
    str1: &[WideChar],
    str2: &[WideChar],
) -> i32 {
    if validate_compare_flags(flags).is_err() {
        return 0;
    }
    compare_string_ex_simple(sort, locale, flags, str1, str2)
}

pub fn compare_string_ordinal_api(
    str1: &[WideChar],
    str2: &[WideChar],
    case_insensitive: bool,
) -> i32 {
    crate::nls::sort::compare_string_ordinal(str1, str2, case_insensitive)
}

pub fn get_nls_sort_key(
    sort: &SortTable,
    sortid: &SortGuid,
    flags: u32,
    src: &[WideChar],
) -> Vec<u8> {
    get_sortkey(sort, sortid, flags, src)
}

pub fn find_nls_string_ex(
    sort: &SortTable,
    sortid: &SortGuid,
    flags: u32,
    src: &[WideChar],
    value: &[WideChar],
) -> Option<(usize, usize)> {
    let except = resolve_except(sortid, flags);
    let case_mask = case_mask_for(flags);
    let mut compr_tables: [Option<usize>; 8] = [None; 8];

    let mut val = SortKeyState::init(flags, value.len(), Vec::with_capacity(256), 256);
    let mut vpos = 0;
    while vpos < value.len() {
        vpos += append_w(sort, sortid, flags, value, vpos, case_mask, except, &mut compr_tables, &mut val, true);
    }
    let have_extra_val = remove_unneeded_weights(sortid, &mut val);

    let mut found: Option<(usize, usize)> = None;

    for start in 0..src.len() {
        let mut s = SortKeyState::init(flags, src.len(), Vec::with_capacity(32), 32);
        let mut pos = start;
        let mut matched = false;

        for len in (start + 1)..=src.len() {
            while pos < len && s.primary_pos <= val.key_primary_buf_len() {
                while pos < len && s.key_primary_buf_is_empty() {
                    pos += append_w(sort, sortid, flags, src, pos, case_mask, except, &mut compr_tables, &mut s, true);
                }
                if s.primary_pos + s.key_primary_buf_len() > val.key_primary_buf_len() {
                    break;
                }
                if !s.key_primary_buf_matches(&val, s.primary_pos) {
                    break;
                }
                s.advance_primary(val.key_primary_buf_len());
                s.clear_primary();
            }
            if s.primary_pos < val.key_primary_buf_len() {
                continue;
            }

            let have_extra = remove_unneeded_weights(sortid, &mut s);
            if s.key_diacritic_compare(&val) != 0 {
                continue;
            }
            if s.key_case_compare(&val) != 0 {
                continue;
            }
            if have_extra && have_extra_val {
                let mut extra_ok = true;
                for i in 0..4 {
                    if s.key_extra_compare(&val, i) != 0 {
                        extra_ok = false;
                        break;
                    }
                }
                if !extra_ok {
                    continue;
                }
            } else if have_extra || have_extra_val {
                continue;
            }
            if s.key_special_compare(&val) != 0 {
                continue;
            }

            found = Some((start, pos - start));
            matched = true;
            break;
        }

        if (flags & FIND_STARTSWITH) != 0 && matched {
            break;
        }
        if (flags & FIND_FROMSTART) != 0 && found.is_some() {
            break;
        }
    }

    if let Some((idx, len)) = found {
        if (flags & FIND_ENDSWITH) != 0 && idx + len != src.len() {
            return None;
        }
        Some((idx, len))
    } else {
        None
    }
}

fn resolve_except(sortid: &SortGuid, flags: u32) -> u32 {
    let mut except = sortid.except;
    if (flags & NORM_LINGUISTIC_CASING) != 0 && except != 0 && sortid.ling_except != 0 {
        except = sortid.ling_except;
    }
    except
}

fn case_mask_for(flags: u32) -> u8 {
    let mut mask = 0x3fu8;
    if (flags & NORM_IGNORECASE) != 0 {
        mask &= !(CASE_UPPER | CASE_SUBSCRIPT);
    }
    if (flags & NORM_IGNOREWIDTH) != 0 {
        mask &= !CASE_FULLWIDTH;
    }
    if (flags & NORM_IGNOREKANATYPE) != 0 {
        mask &= !CASE_KATAKANA;
    }
    mask
}

fn remove_unneeded_weights(sortid: &SortGuid, s: &mut SortKeyState) -> bool {
    if (sortid.flags & FLAG_REVERSEDIACRITICS) != 0 {
        s.reverse_diacritic();
    }
    s.truncate_trailing_diacritic(2);
    s.truncate_trailing_case(2);
    !s.key_extra_buf_is_empty(2)
}
