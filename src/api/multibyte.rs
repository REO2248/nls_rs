use crate::context::NlsContext;
use crate::error::NlsResult;
use crate::types::{CodePage, WideChar};

pub fn multibyte_to_wide_char(
    ctx: &NlsContext,
    codepage: CodePage,
    flags: u32,
    src: &[u8],
) -> NlsResult<Vec<WideChar>> {
    if src.is_empty() {
        return Err(crate::error::NlsError::InvalidParameter);
    }
    match codepage.0 {
        42 => {
            let size = crate::convert::symbol::mb_to_wide_symbol(flags, src, &mut [])?;
            let mut buf = vec![0u16; size];
            let n = crate::convert::symbol::mb_to_wide_symbol(flags, src, &mut buf)?;
            buf.truncate(n);
            Ok(buf)
        }
        65000 => {
            let size = crate::convert::utf7::mb_to_wide_utf7(flags, src, &mut [])?;
            let mut buf = vec![0u16; size];
            let n = crate::convert::utf7::mb_to_wide_utf7(flags, src, &mut buf)?;
            buf.truncate(n);
            Ok(buf)
        }
        _ => {
            let table = ctx.resolve_codepage(codepage)?;
            if table.is_utf8() {
                let size = crate::convert::flags::mb_to_wide_utf8_flags(flags, src, &mut [])?;
                let mut buf = vec![0u16; size];
                let n = crate::convert::flags::mb_to_wide_utf8_flags(flags, src, &mut buf)?;
                buf.truncate(n);
                Ok(buf)
            } else {
                let size = crate::convert::flags::mb_to_wide_codepage(&table, Some(ctx.norm_table()), flags, src, &mut [])?;
                let mut buf = vec![0u16; size];
                let n = crate::convert::flags::mb_to_wide_codepage(&table, Some(ctx.norm_table()), flags, src, &mut buf)?;
                buf.truncate(n);
                Ok(buf)
            }
        }
    }
}

pub fn wide_char_to_multibyte(
    ctx: &NlsContext,
    codepage: CodePage,
    flags: u32,
    src: &[WideChar],
    defchar: Option<&[u8]>,
) -> NlsResult<(Vec<u8>, bool)> {
    if src.is_empty() {
        return Err(crate::error::NlsError::InvalidParameter);
    }
    match codepage.0 {
        42 => {
            let size = crate::convert::symbol::wide_to_mb_symbol(flags, src, &mut [])?;
            let mut buf = vec![0u8; size];
            let n = crate::convert::symbol::wide_to_mb_symbol(flags, src, &mut buf)?;
            buf.truncate(n);
            Ok((buf, false))
        }
        65000 => {
            let size = crate::convert::utf7::wide_to_mb_utf7(flags, src, &mut [])?;
            let mut buf = vec![0u8; size];
            let n = crate::convert::utf7::wide_to_mb_utf7(flags, src, &mut buf)?;
            buf.truncate(n);
            Ok((buf, false))
        }
        _ => {
            let table = ctx.resolve_codepage(codepage)?;
            if table.is_utf8() {
                let (size, used) = crate::convert::flags::wide_to_mb_utf8_flags_with_used(flags, src, &mut [])?;
                let mut buf = vec![0u8; size];
                let (n, used2) = crate::convert::flags::wide_to_mb_utf8_flags_with_used(flags, src, &mut buf)?;
                buf.truncate(n);
                Ok((buf, used || used2))
            } else {
                let (size, used) = crate::convert::flags::wide_to_mb_codepage(&table, Some(ctx.norm_table()), flags, src, &mut [], defchar)?;
                let mut buf = vec![0u8; size];
                let (n, used2) = crate::convert::flags::wide_to_mb_codepage(&table, Some(ctx.norm_table()), flags, src, &mut buf, defchar)?;
                buf.truncate(n);
                Ok((buf, used || used2))
            }
        }
    }
}
