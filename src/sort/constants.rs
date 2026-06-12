
pub const CASE_FULLWIDTH: u8 = 0x01;
pub const CASE_FULLSIZE: u8 = 0x02;
pub const CASE_SUBSCRIPT: u8 = 0x08;
pub const CASE_UPPER: u8 = 0x10;
pub const CASE_KATAKANA: u8 = 0x20;
pub const CASE_COMPR_2: u8 = 0x40;
pub const CASE_COMPR_4: u8 = 0x80;
pub const CASE_COMPR_6: u8 = 0xc0;

pub const FLAG_HAS_3_BYTE_WEIGHTS: u32 = 0x01;
pub const FLAG_REVERSEDIACRITICS: u32 = 0x10;

pub const SCRIPT_UNSORTABLE: u8 = 0;
pub const SCRIPT_NONSPACE_MARK: u8 = 1;
pub const SCRIPT_EXPANSION: u8 = 2;
pub const SCRIPT_EASTASIA_SPECIAL: u8 = 3;
pub const SCRIPT_JAMO_SPECIAL: u8 = 4;
pub const SCRIPT_EXTENSION_A: u8 = 5;
pub const SCRIPT_PUNCTUATION: u8 = 6;
pub const SCRIPT_SYMBOL_1: u8 = 7;
pub const SCRIPT_SYMBOL_2: u8 = 8;
pub const SCRIPT_SYMBOL_3: u8 = 9;
pub const SCRIPT_SYMBOL_4: u8 = 10;
pub const SCRIPT_SYMBOL_5: u8 = 11;
pub const SCRIPT_SYMBOL_6: u8 = 12;
pub const SCRIPT_DIGIT: u8 = 13;
pub const SCRIPT_KANA: u8 = 34;
pub const SCRIPT_HEBREW: u8 = 40;
pub const SCRIPT_ARABIC: u8 = 41;
pub const SCRIPT_PUA_FIRST: u8 = 169;
pub const SCRIPT_PUA_LAST: u8 = 175;
pub const SCRIPT_CJK_FIRST: u8 = 192;
pub const SCRIPT_CJK_LAST: u8 = 239;

pub const NORM_IGNORECASE: u32 = 0x00000001;
pub const NORM_IGNORENONSPACE: u32 = 0x00000002;
pub const NORM_IGNORESYMBOLS: u32 = 0x00000004;
pub const NORM_IGNOREKANATYPE: u32 = 0x00010000;
pub const NORM_IGNOREWIDTH: u32 = 0x00020000;
pub const NORM_LINGUISTIC_CASING: u32 = 0x0800_0000;
pub const NORM_DIACRITICS_EXTENSION: u32 = 0x1000_0000;

pub const LINGUISTIC_IGNOREDIACRITIC: u32 = 0x00000010;
pub const LINGUISTIC_IGNORECASE: u32 = 0x00000020;

pub const SORT_STRINGSORT: u32 = 0x00001000;
pub const SORT_DIGITSASNUMBERS: u32 = 0x00000008;

pub const LCMAP_SORTKEY: u32 = 0x00000400;
pub const LCMAP_BYTEREV: u32 = 0x00000800;
pub const LCMAP_LOWERCASE: u32 = 0x00000100;
pub const LCMAP_UPPERCASE: u32 = 0x00000200;
pub const LCMAP_LINGUISTIC_CASING: u32 = 0x01000000;
pub const LCMAP_HIRAGANA: u32 = 0x00100000;
pub const LCMAP_KATAKANA: u32 = 0x00200000;
pub const LCMAP_HALFWIDTH: u32 = 0x00400000;
pub const LCMAP_FULLWIDTH: u32 = 0x00800000;
pub const LCMAP_SIMPLIFIED_CHINESE: u32 = 0x02000000;
pub const LCMAP_TRADITIONAL_CHINESE: u32 = 0x04000000;

pub const FIND_STARTSWITH: u32 = 0x00100000;
pub const FIND_ENDSWITH: u32 = 0x00200000;
pub const FIND_FROMSTART: u32 = 0x00400000;

pub const HANGUL_SBASE: u32 = 0xac00;
pub const HANGUL_LCOUNT: u32 = 19;
pub const HANGUL_VCOUNT: u32 = 21;
pub const HANGUL_TCOUNT: u32 = 28;

#[inline]
pub fn compression_size(len: i32) -> i32 {
    2 + len + (len & 1)
}

#[inline]
pub fn sort_id_from_lcid(lcid: u32) -> u16 {
    ((lcid >> 16) & 0x0f) as u16
}
