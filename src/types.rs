
pub type WideChar = u16;

pub type Lcid = u32;

pub type LangId = u16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CodePage(pub u32);

impl CodePage {
    pub const ACP: CodePage = CodePage(0);
    pub const OEMCP: CodePage = CodePage(1);
    pub const MACCP: CodePage = CodePage(2);
    pub const THREAD_ACP: CodePage = CodePage(3);
    pub const SYMBOL: CodePage = CodePage(42);
    pub const UTF7: CodePage = CodePage(65000);
    pub const UTF8: CodePage = CodePage(65001);
    pub const UNIXCP: CodePage = CodePage(65010);
}

pub const MB_PRECOMPOSED: u32 = 0x00000001;
pub const MB_COMPOSITE: u32 = 0x00000002;
pub const MB_USEGLYPHCHARS: u32 = 0x00000004;
pub const MB_ERR_INVALID_CHARS: u32 = 0x00000008;

pub const WC_DISCARDNS: u32 = 0x0010;
pub const WC_SEPCHARS: u32 = 0x0020;
pub const WC_DEFAULTCHAR: u32 = 0x0040;
pub const WC_ERR_INVALID_CHARS: u32 = 0x0080;
pub const WC_COMPOSITECHECK: u32 = 0x0200;
pub const WC_NO_BEST_FIT_CHARS: u32 = 0x0400;

pub const HIGH_SURROGATE_START: u16 = 0xd800;
pub const HIGH_SURROGATE_END: u16 = 0xdbff;
pub const LOW_SURROGATE_START: u16 = 0xdc00;
pub const LOW_SURROGATE_END: u16 = 0xdfff;

#[inline]
pub const fn is_high_surrogate(ch: u16) -> bool {
    ch >= HIGH_SURROGATE_START && ch <= HIGH_SURROGATE_END
}

#[inline]
pub const fn is_low_surrogate(ch: u16) -> bool {
    ch >= LOW_SURROGATE_START && ch <= LOW_SURROGATE_END
}

#[inline]
pub fn get_utf16(src: &[WideChar], ch: &mut u32) -> Option<usize> {
    if src.is_empty() {
        return None;
    }
    if is_high_surrogate(src[0]) {
        if src.len() <= 1 || !is_low_surrogate(src[1]) {
            return None;
        }
        *ch = 0x10000 + (((src[0] & 0x3ff) as u32) << 10) + (src[1] & 0x3ff) as u32;
        Some(2)
    } else if is_low_surrogate(src[0]) {
        None
    } else {
        *ch = src[0] as u32;
        Some(1)
    }
}

#[inline]
pub fn put_utf16(dst: &mut [WideChar], ch: u32) -> usize {
    if ch >= 0x10000 {
        let ch = ch - 0x10000;
        dst[0] = 0xd800 | ((ch >> 10) as u16);
        dst[1] = 0xdc00 | ((ch & 0x3ff) as u16);
        2
    } else {
        dst[0] = ch as u16;
        1
    }
}

#[inline]
pub fn casemap_ascii(ch: u16) -> u16 {
    if (ch as u8).is_ascii_lowercase() {
        ch - (b'a' - b'A') as u16
    } else {
        ch
    }
}

pub const NORMALIZATION_C: u32 = 1;
pub const NORMALIZATION_D: u32 = 2;
pub const NORMALIZATION_KC: u32 = 5;
pub const NORMALIZATION_KD: u32 = 6;

pub const CSTR_LESS_THAN: i32 = 1;
pub const CSTR_EQUAL: i32 = 2;
pub const CSTR_GREATER_THAN: i32 = 3;

pub const LOCALE_USER_DEFAULT: Lcid = 0x0400;
pub const LOCALE_SYSTEM_DEFAULT: Lcid = 0x0800;
pub const LOCALE_NEUTRAL: Lcid = 0x0000;
pub const LOCALE_CUSTOM_DEFAULT: Lcid = 0x0c00;
pub const LOCALE_CUSTOM_UNSPECIFIED: Lcid = 0x1000;
pub const LOCALE_CUSTOM_UI_DEFAULT: Lcid = 0x1400;
pub const LOCALE_NAME_MAX_LENGTH: usize = 85;

pub const LOCALE_NAME_USER_DEFAULT: &str = "!!user-default";

pub const LOCALE_NOUSEROVERRIDE: u32 = 0x8000_0000;
pub const LOCALE_USE_CP_ACP: u32 = 0x4000_0000;
pub const LOCALE_RETURN_NUMBER: u32 = 0x2000_0000;
pub const LOCALE_RETURN_GENITIVE_NAMES: u32 = 0x1000_0000;
pub const LOCALE_ALLOW_NEUTRAL_NAMES: u32 = 0x0800_0000;

pub const LOCALE_ILANGUAGE: u32 = 0x0001;
pub const LOCALE_SLANGUAGE: u32 = 0x0002;
pub const LOCALE_SLOCALIZEDDISPLAYNAME: u32 = 0x0002;
pub const LOCALE_SENGLANGUAGE: u32 = 0x1001;
pub const LOCALE_SABBREVLANGNAME: u32 = 0x0003;
pub const LOCALE_SNATIVELANGNAME: u32 = 0x0004;
pub const LOCALE_ICOUNTRY: u32 = 0x0005;
pub const LOCALE_SLOCALIZEDCOUNTRYNAME: u32 = 0x0006;
pub const LOCALE_SENGCOUNTRY: u32 = 0x1002;
pub const LOCALE_SABBREVCTRYNAME: u32 = 0x0007;
pub const LOCALE_SNATIVECTRYNAME: u32 = 0x0008;
pub const LOCALE_IDEFAULTLANGUAGE: u32 = 0x0009;
pub const LOCALE_IDEFAULTCOUNTRY: u32 = 0x000a;
pub const LOCALE_IDEFAULTCODEPAGE: u32 = 0x000b;
pub const LOCALE_IDEFAULTANSICODEPAGE: u32 = 0x1004;
pub const LOCALE_IDEFAULTMACCODEPAGE: u32 = 0x1011;
pub const LOCALE_SLIST: u32 = 0x000c;
pub const LOCALE_IMEASURE: u32 = 0x000d;
pub const LOCALE_SDECIMAL: u32 = 0x000e;
pub const LOCALE_STHOUSAND: u32 = 0x000f;
pub const LOCALE_SGROUPING: u32 = 0x0010;
pub const LOCALE_IDIGITS: u32 = 0x0011;
pub const LOCALE_ILZERO: u32 = 0x0012;
pub const LOCALE_INEGNUMBER: u32 = 0x1010;
pub const LOCALE_SNATIVEDIGITS: u32 = 0x0013;
pub const LOCALE_SCURRENCY: u32 = 0x0014;
pub const LOCALE_SINTLSYMBOL: u32 = 0x0015;
pub const LOCALE_SMONDECIMALSEP: u32 = 0x0016;
pub const LOCALE_SMONTHOUSANDSEP: u32 = 0x0017;
pub const LOCALE_SMONGROUPING: u32 = 0x0018;
pub const LOCALE_ICURRDIGITS: u32 = 0x0019;
pub const LOCALE_IINTLCURRDIGITS: u32 = 0x001a;
pub const LOCALE_ICURRENCY: u32 = 0x001b;
pub const LOCALE_INEGCURR: u32 = 0x001c;
pub const LOCALE_SDATE: u32 = 0x001d;
pub const LOCALE_STIME: u32 = 0x001e;
pub const LOCALE_SSHORTDATE: u32 = 0x001f;
pub const LOCALE_SLONGDATE: u32 = 0x0020;
pub const LOCALE_STIMEFORMAT: u32 = 0x1003;
pub const LOCALE_IDATE: u32 = 0x0021;
pub const LOCALE_ILDATE: u32 = 0x0022;
pub const LOCALE_ITIME: u32 = 0x0023;
pub const LOCALE_ITIMEMARKPOSN: u32 = 0x1005;
pub const LOCALE_ICENTURY: u32 = 0x0024;
pub const LOCALE_ITLZERO: u32 = 0x0025;
pub const LOCALE_IDAYLZERO: u32 = 0x0026;
pub const LOCALE_IMONLZERO: u32 = 0x0027;
pub const LOCALE_S1159: u32 = 0x0028;
pub const LOCALE_S2359: u32 = 0x0029;
pub const LOCALE_ICALENDARTYPE: u32 = 0x1009;
pub const LOCALE_IOPTIONALCALENDAR: u32 = 0x100b;
pub const LOCALE_IFIRSTDAYOFWEEK: u32 = 0x100c;
pub const LOCALE_IFIRSTWEEKOFYEAR: u32 = 0x100d;
pub const LOCALE_SDAYNAME1: u32 = 0x002a;
pub const LOCALE_SABBREVDAYNAME1: u32 = 0x0031;
pub const LOCALE_SMONTHNAME1: u32 = 0x0038;
pub const LOCALE_SABBREVMONTHNAME1: u32 = 0x0044;
pub const LOCALE_SPOSITIVESIGN: u32 = 0x0050;
pub const LOCALE_SNEGATIVESIGN: u32 = 0x0051;
pub const LOCALE_IPOSSIGNPOSN: u32 = 0x0052;
pub const LOCALE_INEGSIGNPOSN: u32 = 0x0053;
pub const LOCALE_IPOSSYMPRECEDES: u32 = 0x0054;
pub const LOCALE_IPOSSEPBYSPACE: u32 = 0x0055;
pub const LOCALE_INEGSYMPRECEDES: u32 = 0x0056;
pub const LOCALE_INEGSEPBYSPACE: u32 = 0x0057;
pub const LOCALE_SISO639LANGNAME: u32 = 0x0059;
pub const LOCALE_SISO3166CTRYNAME: u32 = 0x005a;
pub const LOCALE_IGEOID: u32 = 0x005b;
pub const LOCALE_SNAME: u32 = 0x005c;
pub const LOCALE_SDURATION: u32 = 0x005d;
pub const LOCALE_SKEYBOARDSTOINSTALL: u32 = 0x005e;
pub const LOCALE_SSHORTESTDAYNAME1: u32 = 0x0060;
pub const LOCALE_SISO639LANGNAME2: u32 = 0x0067;
pub const LOCALE_SISO3166CTRYNAME2: u32 = 0x0068;
pub const LOCALE_SNAN: u32 = 0x0069;
pub const LOCALE_SPOSINFINITY: u32 = 0x006a;
pub const LOCALE_SNEGINFINITY: u32 = 0x006b;
pub const LOCALE_SSCRIPTS: u32 = 0x006c;
pub const LOCALE_SPARENT: u32 = 0x006d;
pub const LOCALE_SCONSOLEFALLBACKNAME: u32 = 0x006e;
pub const LOCALE_SLOCALIZEDLANGUAGENAME: u32 = 0x006f;
pub const LOCALE_IREADINGLAYOUT: u32 = 0x0070;
pub const LOCALE_INEUTRAL: u32 = 0x0071;
pub const LOCALE_SENGLISHDISPLAYNAME: u32 = 0x0072;
pub const LOCALE_SNATIVEDISPLAYNAME: u32 = 0x0073;
pub const LOCALE_INEGATIVEPERCENT: u32 = 0x0074;
pub const LOCALE_IPOSITIVEPERCENT: u32 = 0x0075;
pub const LOCALE_SPERCENT: u32 = 0x0076;
pub const LOCALE_SPERMILLE: u32 = 0x0077;
pub const LOCALE_SMONTHDAY: u32 = 0x0078;
pub const LOCALE_SSHORTTIME: u32 = 0x0079;
pub const LOCALE_SOPENTYPELANGUAGETAG: u32 = 0x007a;
pub const LOCALE_SSORTLOCALE: u32 = 0x007b;
pub const LOCALE_SRELATIVELONGDATE: u32 = 0x007c;
pub const LOCALE_SSHORTESTAM: u32 = 0x007e;
pub const LOCALE_SSHORTESTPM: u32 = 0x007f;
pub const LOCALE_IDEFAULTEBCDICCODEPAGE: u32 = 0x1012;
pub const LOCALE_IPAPERSIZE: u32 = 0x100a;
pub const LOCALE_SENGCURRNAME: u32 = 0x1007;
pub const LOCALE_SNATIVECURRNAME: u32 = 0x1008;
pub const LOCALE_SYEARMONTH: u32 = 0x1006;
pub const LOCALE_SSORTNAME: u32 = 0x1013;
pub const LOCALE_IDIGITSUBSTITUTION: u32 = 0x1014;
pub const LOCALE_SMONTHNAME13: u32 = 0x100e;
pub const LOCALE_SABBREVMONTHNAME13: u32 = 0x100f;
pub const LOCALE_FONTSIGNATURE: u32 = 0x0058;

pub const NLS_SECTION_SORTKEYS: u32 = 9;
pub const NLS_SECTION_CASEMAP: u32 = 10;
pub const NLS_SECTION_CODEPAGE: u32 = 11;
pub const NLS_SECTION_NORMALIZE: u32 = 12;
