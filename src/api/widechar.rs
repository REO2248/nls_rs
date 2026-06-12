use crate::error::NlsResult;
use crate::types::{CodePage, WideChar};

pub fn wide_char_to_multibyte_len(
    ctx: &crate::context::NlsContext,
    codepage: CodePage,
    flags: u32,
    src: &[WideChar],
    dst: &mut [u8],
    defchar: Option<&[u8]>,
) -> NlsResult<i32> {
    let (n, _) = super::widechar::wide_char_to_multibyte_len_with_used(ctx, codepage, flags, src, dst, defchar)?;
    Ok(n)
}

pub fn wide_char_to_multibyte_len_with_used(
    ctx: &crate::context::NlsContext,
    codepage: CodePage,
    flags: u32,
    src: &[WideChar],
    dst: &mut [u8],
    defchar: Option<&[u8]>,
) -> NlsResult<(i32, bool)> {
    if src.is_empty() {
        return Err(crate::error::NlsError::InvalidParameter);
    }
    match codepage.0 {
        42 => {
            let n = crate::convert::symbol::wide_to_mb_symbol(flags, src, dst)?;
            Ok((n as i32, false))
        }
        65000 => {
            let n = crate::convert::utf7::wide_to_mb_utf7(flags, src, dst)?;
            Ok((n as i32, false))
        }
        _ => {
            let table = ctx.resolve_codepage(codepage)?;
            if table.is_utf8() {
                let (n, used) = crate::convert::flags::wide_to_mb_utf8_flags_with_used(flags, src, dst)?;
                Ok((n as i32, used))
            } else {
                let (n, used) = crate::convert::flags::wide_to_mb_codepage(&table, Some(ctx.norm_table()), flags, src, dst, defchar)?;
                Ok((n as i32, used))
            }
        }
    }
}
