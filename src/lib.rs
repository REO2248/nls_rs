
pub mod api;
pub mod context;
pub mod convert;
pub mod error;
pub mod nls;
pub mod sort;
pub mod types;

pub use context::{NlsConfig, NlsContext};
pub use error::{NlsError, NlsResult, NtStatus, WinError};
pub use nls::{NlsBytes, NlsStore};
pub use types::CodePage;

#[cfg(test)]
mod tests {
    use crate::convert::utf8::{mb_to_wide_utf8, wide_to_mb_utf8};
    use crate::types::*;

    // ===== UTF-8 変換テスト =====

    #[test]
    fn utf8_ascii_roundtrip() {
        let input = b"Hello, World!";
        let mut wide = vec![0u16; input.len()];
        let (n, _) = mb_to_wide_utf8(input, &mut wide, false).unwrap();
        wide.truncate(n);
        assert_eq!(wide.len(), 13);
        assert_eq!(wide[0], b'H' as u16);

        let mut output = vec![0u8; n * 4];
        let (m, _) = wide_to_mb_utf8(&wide, &mut output, false).unwrap();
        output.truncate(m);
        assert_eq!(&output, input);
    }

    #[test]
    fn utf8_japanese() {
        let input = "あいうえお".as_bytes();
        let mut wide = vec![0u16; input.len()];
        let (n, _) = mb_to_wide_utf8(input, &mut wide, false).unwrap();
        wide.truncate(n);
        assert_eq!(n, 5);
        assert_eq!(wide[0], 0x3042); // あ
        assert_eq!(wide[1], 0x3044); // い
        assert_eq!(wide[2], 0x3046); // う
        assert_eq!(wide[3], 0x3048); // え
        assert_eq!(wide[4], 0x304a); // お
    }

    #[test]
    fn utf8_emoji() {
        let input = "😀".as_bytes();
        let mut wide = vec![0u16; input.len() + 2];
        let (n, _) = mb_to_wide_utf8(input, &mut wide, false).unwrap();
        wide.truncate(n);
        assert_eq!(n, 2);
        assert!(is_high_surrogate(wide[0]));
        assert!(is_low_surrogate(wide[1]));
    }

    #[test]
    fn utf8_surrogate_pair_roundtrip() {
        let input = "𐍈".as_bytes();
        let mut wide = vec![0u16; input.len() + 2];
        let (n, _) = mb_to_wide_utf8(input, &mut wide, false).unwrap();
        wide.truncate(n);

        let mut output = vec![0u8; 8];
        let (m, _) = wide_to_mb_utf8(&wide, &mut output, false).unwrap();
        output.truncate(m);
        assert_eq!(&output, input);
    }

    #[test]
    fn utf8_invalid_sequence_replacement() {
        let input = [0xff, 0xfe, 0xfd];
        let mut wide = vec![0u16; 4];
        let (n, status) = mb_to_wide_utf8(&input, &mut wide, false).unwrap();
        wide.truncate(n);
        assert!(status == crate::error::NtStatus::SomeNotMapped);
        assert!(n > 0);
    }

    #[test]
    fn utf8_err_on_invalid() {
        let input = [0xff, 0xfe];
        let mut wide = vec![0u16; 4];
        let result = mb_to_wide_utf8(&input, &mut wide, true);
        assert!(result.is_err());
    }

    #[test]
    fn utf8_empty_input() {
        let input = b"";
        let mut wide = vec![0u16; 1];
        let (n, _) = mb_to_wide_utf8(input, &mut wide, false).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn utf16_to_utf8_ascii() {
        let wide: Vec<u16> = vec![b'A' as u16, b'Z' as u16, b'0' as u16];
        let mut output = vec![0u8; 10];
        let (n, _) = wide_to_mb_utf8(&wide, &mut output, false).unwrap();
        output.truncate(n);
        assert_eq!(&output, b"AZ0");
    }

    #[test]
    fn utf16_to_utf8_japanese() {
        let wide: Vec<u16> = vec![0x3042, 0x3044, 0x3046];
        let mut output = vec![0u8; 20];
        let (n, _) = wide_to_mb_utf8(&wide, &mut output, false).unwrap();
        output.truncate(n);
        let expected = "あいう".as_bytes();
        assert_eq!(&output, expected);
    }

    #[test]
    fn utf16_to_utf8_surrogate_pair() {
        let wide: Vec<u16> = vec![0xd83d, 0xde00]; // 😀
        let mut output = vec![0u8; 8];
        let (n, _) = wide_to_mb_utf8(&wide, &mut output, false).unwrap();
        output.truncate(n);
        let expected = "😀".as_bytes();
        assert_eq!(&output, expected);
    }

    // ===== 型・定数テスト =====

    #[test]
    fn code_page_constants() {
        assert_eq!(CodePage::UTF8.0, 65001);
        assert_eq!(CodePage::UTF7.0, 65000);
        assert_eq!(CodePage::SYMBOL.0, 42);
        assert_eq!(CodePage::ACP.0, 0);
        assert_eq!(CodePage::OEMCP.0, 1);
        assert_eq!(CodePage::MACCP.0, 2);
        assert_eq!(CodePage::THREAD_ACP.0, 3);
    }

    #[test]
    fn surrogate_helpers() {
        assert!(is_high_surrogate(0xd800));
        assert!(is_high_surrogate(0xdbff));
        assert!(!is_high_surrogate(0xdc00));
        assert!(!is_high_surrogate(0xdfff));
        assert!(is_low_surrogate(0xdc00));
        assert!(is_low_surrogate(0xdfff));
        assert!(!is_low_surrogate(0xd800));
        assert!(!is_low_surrogate(0xdbff));
    }

    #[test]
    fn get_put_utf16_bmp() {
        let wide = vec![0x0041]; // 'A'
        let mut ch = 0u32;
        let n = get_utf16(&wide, &mut ch).unwrap();
        assert_eq!(n, 1);
        assert_eq!(ch, 0x0041);

        let mut dst = [0u16; 2];
        let m = put_utf16(&mut dst, ch);
        assert_eq!(m, 1);
        assert_eq!(dst[0], 0x0041);
    }

    #[test]
    fn get_put_utf16_supplementary() {
        let wide = vec![0xd83d, 0xde00]; // 😀
        let mut ch = 0u32;
        let n = get_utf16(&wide, &mut ch).unwrap();
        assert_eq!(n, 2);
        assert_eq!(ch, 0x1f600);

        let mut dst = [0u16; 2];
        let m = put_utf16(&mut dst, ch);
        assert_eq!(m, 2);
        assert_eq!(dst[0], 0xd83d);
        assert_eq!(dst[1], 0xde00);
    }

    #[test]
    fn test_casemap_ascii() {
        assert_eq!(super::types::casemap_ascii(b'a' as u16), b'A' as u16);
        assert_eq!(super::types::casemap_ascii(b'z' as u16), b'Z' as u16);
        assert_eq!(super::types::casemap_ascii(b'A' as u16), b'A' as u16);
        assert_eq!(super::types::casemap_ascii(b'0' as u16), b'0' as u16);
        assert_eq!(super::types::casemap_ascii(0x3042), 0x3042);
    }

    // ===== エラーテスト =====

    #[test]
    fn error_types() {
        let err = crate::error::NlsError::InvalidCodePage(999);
        assert_eq!(err.win_error(), crate::error::WinError::InvalidParameter);

        let err = crate::error::NlsError::NoUnicodeTranslation;
        assert_eq!(err.win_error(), crate::error::WinError::NoUnicodeTranslation);

        let err = crate::error::NlsError::InsufficientBuffer { needed: 10, got: 5 };
        assert_eq!(err.win_error(), crate::error::WinError::InsufficientBuffer);
    }

    #[test]
    fn nt_status() {
        assert!(crate::error::NtStatus::Success.is_success());
        assert!(!crate::error::NtStatus::BufferTooSmall.is_success());
        assert!(!crate::error::NtStatus::NoUnicodeTranslation.is_success());
    }

    // ===== Symbol (CP42) テスト =====

    #[test]
    fn symbol_to_wide() {
        let src = b"AB";
        let mut wide = vec![0u16; 2];
        let n = crate::convert::symbol::mb_to_wide_symbol(0, src, &mut wide).unwrap();
        assert_eq!(n, 2);
        assert_eq!(wide[0], b'A' as u16 + 0xf000);
        assert_eq!(wide[1], b'B' as u16 + 0xf000);
    }

    #[test]
    fn symbol_from_wide() {
        let wide = vec![b'A' as u16 + 0xf000, b'B' as u16 + 0xf000];
        let mut dst = vec![0u8; 2];
        let n = crate::convert::symbol::wide_to_mb_symbol(0, &wide, &mut dst).unwrap();
        assert_eq!(n, 2);
        assert_eq!(dst, b"AB");
    }

    // ===== NlsContext テスト =====

    #[test]
    fn nls_context_minimal() {
        let ctx = crate::NlsContext::from_memory(
            std::collections::HashMap::new(),
            crate::NlsConfig::default(),
        ).unwrap();
        assert_eq!(ctx.locale.system_lcid(), 1033);
    }

    // ===== UTF-7 テスト =====

    #[test]
    fn utf7_ascii_passthrough() {
        let src = b"Hello";
        let mut wide = vec![0u16; 5];
        let n = crate::convert::utf7::mb_to_wide_utf7(0, src, &mut wide).unwrap();
        assert_eq!(n, 5);
        assert_eq!(wide[0], b'H' as u16);
    }

    #[test]
    fn utf7_roundtrip() {
        let src = b"Hello World";
        let mut wide = vec![0u16; 20];
        let n = crate::convert::utf7::mb_to_wide_utf7(0, src, &mut wide).unwrap();
        wide.truncate(n);

        let mut dst = vec![0u8; 40];
        let m = crate::convert::utf7::wide_to_mb_utf7(0, &wide, &mut dst).unwrap();
        dst.truncate(m);
        assert_eq!(&dst, src);
    }

    // ===== ケースマップテスト =====

    #[test]
    fn casemap_upcase() {
        let table = None;
        assert_eq!(crate::convert::casemap::upcase_char(table, b'a' as u16), b'A' as u16);
        assert_eq!(crate::convert::casemap::upcase_char(table, b'z' as u16), b'Z' as u16);
        assert_eq!(crate::convert::casemap::upcase_char(table, b'A' as u16), b'A' as u16);
        assert_eq!(crate::convert::casemap::upcase_char(table, 0x3042), 0x3042); // あ
    }

    #[test]
    fn casemap_downcase() {
        let table = None;
        assert_eq!(crate::convert::casemap::downcase_char(table, b'A' as u16), b'a' as u16);
        assert_eq!(crate::convert::casemap::downcase_char(table, b'Z' as u16), b'z' as u16);
        assert_eq!(crate::convert::casemap::downcase_char(table, b'a' as u16), b'a' as u16);
    }

    // ===== 正規化テスト =====

    #[test]
    fn normalize_loaded() {
        let ctx = crate::NlsContext::from_memory(
            std::collections::HashMap::new(),
            crate::NlsConfig::default(),
        ).unwrap();
        // NormTable is empty by default
        assert!(!ctx.norm_table().is_loaded());
    }
}
