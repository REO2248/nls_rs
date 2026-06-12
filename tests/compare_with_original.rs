use std::collections::HashMap;

/// Original nls_rs と比較する統合テスト

#[test]
fn compare_utf8_conversion() {
    let test_cases: Vec<&[u8]> = vec![
        b"Hello",
        b"ABC123",
        "あいう".as_bytes(),
        "😀".as_bytes(),
    ];

    for input in test_cases {
        let mut wide_new = vec![0u16; input.len() * 2];
        let (n_new, status_new) = nls_rs::convert::utf8::mb_to_wide_utf8(input, &mut wide_new, false).unwrap();
        wide_new.truncate(n_new);

        let mut wide_orig = vec![0u16; input.len() * 2];
        let (n_orig, status_orig) = nls_rs_old::convert::utf8::mb_to_wide_utf8(input, &mut wide_orig, false).unwrap();
        wide_orig.truncate(n_orig);

        assert_eq!(n_new, n_orig, "length mismatch for {:?}", input);
        assert_eq!(wide_new, wide_orig, "output mismatch for {:?}", input);
        assert_eq!(status_new as i32, status_orig as i32, "status mismatch for {:?}", input);
    }
}

#[test]
fn compare_wide_to_utf8_conversion() {
    let test_cases: Vec<Vec<u16>> = vec![
        vec![0x0041, 0x0042, 0x0043],
        vec![0x3042, 0x3044, 0x3046],
        vec![0xd83d, 0xde00],
    ];

    for wide in test_cases {
        let mut out_new = vec![0u8; wide.len() * 4];
        let (n_new, _) = nls_rs::convert::utf8::wide_to_mb_utf8(&wide, &mut out_new, false).unwrap();
        out_new.truncate(n_new);

        let mut out_orig = vec![0u8; wide.len() * 4];
        let (n_orig, _) = nls_rs_old::convert::utf8::wide_to_mb_utf8(&wide, &mut out_orig, false).unwrap();
        out_orig.truncate(n_orig);

        assert_eq!(n_new, n_orig, "length mismatch for {:?}", wide);
        assert_eq!(out_new, out_orig, "output mismatch for {:?}", wide);
    }
}

#[test]
fn compare_symbol_conversion() {
    let src = b"Hello\x80\xff";
    let mut wide_new = vec![0u16; src.len()];
    let n_new = nls_rs::convert::symbol::mb_to_wide_symbol(0, src, &mut wide_new).unwrap();
    wide_new.truncate(n_new);

    let mut wide_orig = vec![0u16; src.len()];
    let n_orig = nls_rs_old::convert::symbol::mb_to_wide_symbol(0, src, &mut wide_orig).unwrap();
    wide_orig.truncate(n_orig);

    assert_eq!(n_new, n_orig);
    assert_eq!(wide_new, wide_orig);
}

#[test]
fn compare_utf7_conversion() {
    let src = b"Hello+World-";
    let mut wide_new = vec![0u16; 20];
    let n_new = nls_rs::convert::utf7::mb_to_wide_utf7(0, src, &mut wide_new).unwrap();
    wide_new.truncate(n_new);

    let mut wide_orig = vec![0u16; 20];
    let n_orig = nls_rs_old::convert::utf7::mb_to_wide_utf7(0, src, &mut wide_orig).unwrap();
    wide_orig.truncate(n_orig);

    assert_eq!(n_new, n_orig);
    assert_eq!(wide_new, wide_orig);
}

#[test]
fn compare_casemap() {
    let chars: Vec<u16> = vec![
        b'a' as u16, b'z' as u16, b'A' as u16, b'Z' as u16,
        b'0' as u16, 0x3042, 0x30a2,
    ];

    for ch in chars {
        let up_new = nls_rs::convert::casemap::upcase_char(None, ch);
        let up_orig = nls_rs_old::convert::casemap::upcase_char(None, ch);
        assert_eq!(up_new, up_orig, "upcase mismatch for U+{:04X}", ch);

        let down_new = nls_rs::convert::casemap::downcase_char(None, ch);
        let down_orig = nls_rs_old::convert::casemap::downcase_char(None, ch);
        assert_eq!(down_new, down_orig, "downcase mismatch for U+{:04X}", ch);
    }
}

#[test]
fn compare_surrogate_helpers() {
    let test_chars: Vec<u16> = vec![0xd800, 0xdbff, 0xdc00, 0xdfff, 0x0041, 0xfffd];

    for ch in test_chars {
        assert_eq!(
            nls_rs::types::is_high_surrogate(ch),
            nls_rs_old::types::is_high_surrogate(ch),
            "high_surrogate mismatch for U+{:04X}",
            ch
        );
        assert_eq!(
            nls_rs::types::is_low_surrogate(ch),
            nls_rs_old::types::is_low_surrogate(ch),
            "low_surrogate mismatch for U+{:04X}",
            ch
        );
    }
}

#[test]
fn compare_get_put_utf16() {
    let test_vals: Vec<u32> = vec![
        0x0041, 0x007f, 0x0080, 0x07ff, 0x0800, 0xffff,
        0x10000, 0x1f600, 0x10ffff,
    ];

    for val in test_vals {
        let mut wide = [0u16; 2];
        let m_new = nls_rs::types::put_utf16(&mut wide, val);
        let mut wide2 = [0u16; 2];
        let m_orig = nls_rs_old::types::put_utf16(&mut wide2, val);
        assert_eq!(m_new, m_orig, "put_utf16 length mismatch for U+{:X}", val);
        assert_eq!(wide, wide2, "put_utf16 output mismatch for U+{:X}", val);

        let mut ch = 0u32;
        let n_new = nls_rs::types::get_utf16(&wide, &mut ch).unwrap();
        let mut ch2 = 0u32;
        let n_orig = nls_rs_old::types::get_utf16(&wide2, &mut ch2).unwrap();
        assert_eq!(n_new, n_orig, "get_utf16 length mismatch for U+{:X}", val);
        assert_eq!(ch, ch2, "get_utf16 output mismatch for U+{:X}", val);
    }
}

#[test]
fn compare_locale_constants() {
    assert_eq!(nls_rs::types::LOCALE_USER_DEFAULT, nls_rs_old::types::LOCALE_USER_DEFAULT);
    assert_eq!(nls_rs::types::LOCALE_SYSTEM_DEFAULT, nls_rs_old::types::LOCALE_SYSTEM_DEFAULT);
    assert_eq!(nls_rs::types::LOCALE_NEUTRAL, nls_rs_old::types::LOCALE_NEUTRAL);
    assert_eq!(nls_rs::types::CSTR_LESS_THAN, nls_rs_old::types::CSTR_LESS_THAN);
    assert_eq!(nls_rs::types::CSTR_EQUAL, nls_rs_old::types::CSTR_EQUAL);
    assert_eq!(nls_rs::types::CSTR_GREATER_THAN, nls_rs_old::types::CSTR_GREATER_THAN);
}

#[test]
fn compare_nls_context_creation() {
    let ctx_new = nls_rs::NlsContext::from_memory(HashMap::new(), nls_rs::NlsConfig::default());
    assert!(ctx_new.is_ok());
    let ctx_new = ctx_new.unwrap();
    assert_eq!(ctx_new.locale.system_lcid(), 1033);
    assert_eq!(ctx_new.locale.user_lcid(), 1033);
}
