use crate::error::{NlsError, NlsResult};
use crate::nls::locale::LocaleDatabase;
use crate::sort::constants::sort_id_from_lcid;
use crate::types::{
    CodePage, Lcid, WideChar, LOCALE_CUSTOM_DEFAULT, LOCALE_CUSTOM_UI_DEFAULT,
    LOCALE_CUSTOM_UNSPECIFIED, LOCALE_IDATE, LOCALE_IDAYLZERO, LOCALE_IDEFAULTANSICODEPAGE,
    LOCALE_IDEFAULTCODEPAGE, LOCALE_IDEFAULTCOUNTRY, LOCALE_IDEFAULTEBCDICCODEPAGE,
    LOCALE_IDEFAULTLANGUAGE, LOCALE_IDEFAULTMACCODEPAGE, LOCALE_IDIGITS, LOCALE_IDIGITSUBSTITUTION,
    LOCALE_IFIRSTDAYOFWEEK, LOCALE_IFIRSTWEEKOFYEAR, LOCALE_IGEOID, LOCALE_ILANGUAGE,
    LOCALE_ILZERO, LOCALE_IMONLZERO, LOCALE_INEGATIVEPERCENT, LOCALE_INEGCURR, LOCALE_INEGNUMBER,
    LOCALE_INEGSEPBYSPACE, LOCALE_INEGSIGNPOSN, LOCALE_INEGSYMPRECEDES, LOCALE_INEUTRAL,
    LOCALE_IPAPERSIZE, LOCALE_IPOSITIVEPERCENT, LOCALE_IPOSSEPBYSPACE, LOCALE_IPOSSIGNPOSN,
    LOCALE_IPOSSYMPRECEDES, LOCALE_IREADINGLAYOUT, LOCALE_ITIMEMARKPOSN, LOCALE_ITIME,
    LOCALE_ITLZERO, LOCALE_ICALENDARTYPE, LOCALE_ICENTURY, LOCALE_ICOUNTRY, LOCALE_ICURRENCY,
    LOCALE_ICURRDIGITS, LOCALE_IINTLCURRDIGITS, LOCALE_IOPTIONALCALENDAR, LOCALE_ILDATE,
    LOCALE_IMEASURE, LOCALE_FONTSIGNATURE, LOCALE_NOUSEROVERRIDE,
    LOCALE_RETURN_GENITIVE_NAMES, LOCALE_RETURN_NUMBER, LOCALE_S1159, LOCALE_S2359,
    LOCALE_SABBREVDAYNAME1, LOCALE_SABBREVLANGNAME, LOCALE_SABBREVMONTHNAME1,
    LOCALE_SABBREVMONTHNAME13, LOCALE_SABBREVCTRYNAME, LOCALE_SCONSOLEFALLBACKNAME,
    LOCALE_SCURRENCY, LOCALE_SDURATION, LOCALE_SDECIMAL, LOCALE_SDAYNAME1,
    LOCALE_SENGCOUNTRY, LOCALE_SENGCURRNAME, LOCALE_SENGLANGUAGE, LOCALE_SENGLISHDISPLAYNAME,
    LOCALE_SGROUPING, LOCALE_SISO3166CTRYNAME, LOCALE_SISO3166CTRYNAME2, LOCALE_SISO639LANGNAME,
    LOCALE_SISO639LANGNAME2, LOCALE_SKEYBOARDSTOINSTALL, LOCALE_SLIST, LOCALE_SLONGDATE,
    LOCALE_SLOCALIZEDCOUNTRYNAME, LOCALE_SMONDECIMALSEP, LOCALE_SMONGROUPING, LOCALE_SMONTHDAY, LOCALE_SMONTHNAME1,
    LOCALE_SMONTHNAME13, LOCALE_SMONTHOUSANDSEP, LOCALE_SNAME, LOCALE_SNAN, LOCALE_SNEGATIVESIGN,
    LOCALE_SNEGINFINITY, LOCALE_SNATIVECTRYNAME, LOCALE_SNATIVECURRNAME, LOCALE_SNATIVEDIGITS,
    LOCALE_SNATIVEDISPLAYNAME, LOCALE_SNATIVELANGNAME, LOCALE_SOPENTYPELANGUAGETAG,
    LOCALE_SPARENT, LOCALE_SPERCENT, LOCALE_SPERMILLE, LOCALE_SPOSINFINITY, LOCALE_SPOSITIVESIGN,
    LOCALE_SRELATIVELONGDATE, LOCALE_SSCRIPTS, LOCALE_SSHORTDATE, LOCALE_SSHORTESTAM,
    LOCALE_SSHORTESTDAYNAME1, LOCALE_SSHORTESTPM, LOCALE_SSHORTTIME, LOCALE_SSORTLOCALE,
    LOCALE_SSORTNAME, LOCALE_STHOUSAND, LOCALE_STIMEFORMAT, LOCALE_SINTLSYMBOL,
    LOCALE_SYEARMONTH, LOCALE_SYSTEM_DEFAULT, LOCALE_USER_DEFAULT,
};

const CP_UTF8: u32 = CodePage::UTF8.0;
const SPERMILLE: [WideChar; 2] = [0x2030, 0];
const IPOSSIGNPOSN: [u8; 16] = [3, 3, 4, 2, 1, 1, 3, 4, 1, 3, 4, 2, 4, 3, 3, 1];
const INEGSIGNPOSN: [u8; 16] = [0, 3, 4, 2, 0, 1, 3, 4, 1, 3, 4, 2, 4, 3, 0, 0];
const INEGSYMPRECEDES: [u8; 17] = [1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0];

struct LocaleStrings<'a> {
    data: &'a [u8],
}

impl<'a> LocaleStrings<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    fn word(&self, pos: u32) -> u16 {
        let off = pos as usize * 2;
        if off + 2 > self.data.len() {
            return 0;
        }
        u16::from_le_bytes([self.data[off], self.data[off + 1]])
    }

    fn copy_wide(&self, pos: u32, dst: &mut [WideChar]) -> usize {
        let start = (pos as usize + 1) * 2;
        let len = self.word(pos) as usize;
        let end = start + len * 2;
        if end > self.data.len() || len + 1 > dst.len() {
            return 0;
        }
        for (i, d) in dst.iter_mut().enumerate().take(len) {
            let off = start + i * 2;
            *d = u16::from_le_bytes([self.data[off], self.data[off + 1]]);
        }
        dst[len] = 0;
        len + 1
    }

    fn wide_len_with_null(&self, pos: u32) -> usize {
        if pos == 0 {
            return 1;
        }
        self.word(pos) as usize + 1
    }

    fn wide_at(&self, pos: u32, idx: usize) -> u16 {
        let off = (pos as usize + 1 + idx) * 2;
        if off + 2 > self.data.len() {
            return 0;
        }
        u16::from_le_bytes([self.data[off], self.data[off + 1]])
    }

    fn array_offset(&self, pos: u32, idx: usize) -> u32 {
        let count = self.word(pos) as usize;
        if idx >= count {
            return 0;
        }
        let base = (pos as usize + 1) * 2 + idx * 4;
        if base + 4 > self.data.len() {
            return 0;
        }
        u32::from_le_bytes(self.data[base..base + 4].try_into().unwrap())
    }

    fn array_count(&self, pos: u32) -> u16 {
        self.word(pos)
    }
}

fn locale_return_string(
    strings: &LocaleStrings<'_>,
    pos: u32,
    lctype: u32,
    buffer: &mut [WideChar],
) -> NlsResult<usize> {
    let datalen = strings.wide_len_with_null(pos);
    if pos == 0 {
        if buffer.is_empty() {
            return Ok(1);
        }
        buffer[0] = 0;
        return Ok(1);
    }
    let mut tmp = vec![0u16; datalen];
    let copied = strings.copy_wide(pos, &mut tmp);
    if copied == 0 && datalen > 1 {
        return Err(NlsError::NlsFileCorrupt("locale string out of range".into()));
    }
    locale_return_data(&tmp, datalen, lctype, buffer)
}

fn locale_return_data(
    data: &[WideChar],
    datalen: usize,
    lctype: u32,
    buffer: &mut [WideChar],
) -> NlsResult<usize> {
    if lctype & LOCALE_RETURN_NUMBER != 0 {
        return Err(NlsError::InvalidFlags(lctype));
    }
    if buffer.is_empty() {
        return Ok(datalen);
    }
    if datalen > buffer.len() {
        return Err(NlsError::InsufficientBuffer { needed: datalen, got: buffer.len() });
    }
    buffer[..datalen].copy_from_slice(&data[..datalen]);
    Ok(datalen)
}

fn locale_return_number(val: u32, lctype: u32, buffer: &mut [WideChar]) -> NlsResult<usize> {
    let ret = if lctype & LOCALE_RETURN_NUMBER != 0 {
        2
    } else {
        let s = match lctype & 0xffff {
            LOCALE_ILANGUAGE | LOCALE_IDEFAULTLANGUAGE => format!("{val:04x}"),
            LOCALE_IDEFAULTEBCDICCODEPAGE => format!("{val:03}"),
            _ => val.to_string(),
        };
        s.encode_utf16().chain(std::iter::once(0)).count()
    };
    if buffer.is_empty() {
        return Ok(ret);
    }
    if ret > buffer.len() {
        return Err(NlsError::InsufficientBuffer { needed: ret, got: buffer.len() });
    }
    if lctype & LOCALE_RETURN_NUMBER != 0 {
        let bytes = val.to_le_bytes();
        buffer[0] = u16::from_le_bytes([bytes[0], bytes[1]]);
        buffer[1] = u16::from_le_bytes([bytes[2], bytes[3]]);
    } else {
        let s = match lctype & 0xffff {
            LOCALE_ILANGUAGE | LOCALE_IDEFAULTLANGUAGE => format!("{val:04x}"),
            LOCALE_IDEFAULTEBCDICCODEPAGE => format!("{val:03}"),
            _ => val.to_string(),
        };
        let wide: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
        buffer[..wide.len()].copy_from_slice(&wide);
    }
    Ok(ret)
}

fn locale_return_grouping(
    strings: &LocaleStrings<'_>,
    pos: u32,
    lctype: u32,
    buffer: &mut [WideChar],
) -> NlsResult<usize> {
    if lctype & LOCALE_RETURN_NUMBER != 0 {
        return Err(NlsError::InvalidFlags(lctype));
    }
    let count = strings.array_count(pos) as usize;
    let mut ret = 2 * count;
    if count > 0 && strings.wide_at(pos, count - 1) != 0 {
        ret += 2;
    }
    if buffer.is_empty() {
        return Ok(ret);
    }
    if ret > buffer.len() {
        return Err(NlsError::InsufficientBuffer { needed: ret, got: buffer.len() });
    }
    let mut out = 0;
    for i in 0..count {
        let ch = strings.wide_at(pos, i);
        if ch == 0 {
            if out > 0 {
                buffer[out - 1] = 0;
            }
            return Ok(ret);
        }
        buffer[out] = b'0' as u16 + ch;
        buffer[out + 1] = b';' as u16;
        out += 2;
    }
    buffer[out] = b'0' as u16;
    buffer[out + 1] = 0;
    Ok(ret)
}

fn locale_return_strarray(
    strings: &LocaleStrings<'_>,
    pos: u32,
    idx: u16,
    lctype: u32,
    buffer: &mut [WideChar],
) -> NlsResult<usize> {
    let count = strings.array_count(pos);
    let off = if idx < count {
        strings.array_offset(pos, idx as usize)
    } else {
        0
    };
    locale_return_string(strings, off, lctype, buffer)
}

fn locale_return_strarray_concat(
    strings: &LocaleStrings<'_>,
    pos: u32,
    lctype: u32,
    buffer: &mut [WideChar],
) -> NlsResult<usize> {
    if lctype & LOCALE_RETURN_NUMBER != 0 {
        return Err(NlsError::InvalidFlags(lctype));
    }
    let count = strings.array_count(pos) as usize;
    let mut ret = 1;
    for i in 0..count {
        ret += strings.wide_len_with_null(strings.array_offset(pos, i)) - 1;
    }
    if buffer.is_empty() {
        return Ok(ret);
    }
    if ret > buffer.len() {
        return Err(NlsError::InsufficientBuffer { needed: ret, got: buffer.len() });
    }
    let mut out = 0;
    for i in 0..count {
        let off = strings.array_offset(pos, i);
        let len = strings.wide_len_with_null(off);
        let mut tmp = vec![0u16; len];
        strings.copy_wide(off, &mut tmp);
        buffer[out..out + len - 1].copy_from_slice(&tmp[..len - 1]);
        out += len - 1;
    }
    buffer[out] = 0;
    Ok(ret)
}

fn find_format(str: &[WideChar], accept: &[WideChar]) -> Option<usize> {
    let mut i = 0;
    while i < str.len() && str[i] != 0 {
        if str[i] == b'\'' as u16 {
            i += 1;
            while i < str.len() && str[i] != 0 {
                if str[i] == b'\'' as u16 {
                    break;
                }
                i += 1;
            }
            if i >= str.len() || str[i] == 0 {
                return None;
            }
        } else if accept.contains(&str[i]) {
            if str[i] == b'd' as u16
                && i + 2 < str.len()
                && str[i + 1] == b'd' as u16
                && str[i + 2] == b'd' as u16
            {
                i += 2;
                while i + 1 < str.len() && str[i + 1] == b'd' as u16 {
                    i += 1;
                }
            }
            return Some(i);
        }
        i += 1;
    }
    None
}

fn get_locale_sortname(lcid: Lcid) -> &'static str {
    let lang = (lcid as u16) & 0x3ff;
    let sort = ((lcid >> 16) & 0x0f) as u16;
    let sub = ((lcid as u16) >> 10) & 0x3f;
    match lang {
        0x04 => match sort {
            0 => match sub {
                1 | 3 | 0x1f => "Stroke Count",
                _ => "Pronunciation",
            },
            1 => "Unicode",
            2 => "Stroke Count",
            3 => "Bopomofo",
            4 => "Radical/Stroke",
            5 => "Surname",
            _ => "Default",
        },
        0x37 => {
            if sort == 1 { "Modern" } else { "Traditional" }
        }
        0x07 => match sub {
            0 | 1 => {
                if sort == 1 { "Phone Book (DIN)" } else { "Dictionary" }
            }
            _ => "Default",
        },
        0x0e => {
            if sort == 1 { "Technical" } else { "Default" }
        }
        0x7f => {
            if sort == 1 { "Maths Alphanumerics" } else { "Default" }
        }
        0x11 => match sort {
            0 => "XJIS",
            1 => "Unicode",
            2 => "Radical/Stroke",
            _ => "Default",
        },
        0x12 => {
            if sort == 1 { "Unicode" } else { "Dictionary" }
        }
        0x0a => match sub {
            0 | 3 => "International",
            1 => "Traditional",
            _ => "Default",
        },
        _ => "Default",
    }
}

fn nls_validate_locale(
    db: &LocaleDatabase,
    lcid: &mut Lcid,
) -> Option<(u32, u16, u16)> {
    match *lcid {
        LOCALE_SYSTEM_DEFAULT => {
            *lcid = db.system_lcid();
            db.find_lcid_index(*lcid).map(|e| (e.0, e.1, e.2))
        }
        x if x == LOCALE_USER_DEFAULT || x == LOCALE_CUSTOM_DEFAULT
            || x == LOCALE_CUSTOM_UNSPECIFIED || x == LOCALE_CUSTOM_UI_DEFAULT => {
            *lcid = db.user_lcid();
            db.find_lcid_index(*lcid).map(|e| (e.0, e.1, e.2))
        }
        _ => db.find_lcid_index(*lcid).map(|e| (e.0, e.1, e.2)),
    }
}

pub fn get_locale_info_w(
    db: &LocaleDatabase,
    lcid: Lcid,
    lctype: u32,
    buffer: &mut [WideChar],
) -> NlsResult<usize> {
    let mut lcid = lcid;
    let validated = nls_validate_locale(db, &mut lcid)
        .ok_or(NlsError::InvalidParameter)?;

    let locale_idx = validated.1 as usize;
    let locale = db.locale_data(locale_idx)
        .ok_or(NlsError::InvalidParameter)?;
    let strings = LocaleStrings::new(db.strings());

    let mut type_ = lctype;
    if Some(locale_idx) != db.find_lcid_index(db.user_lcid()).map(|e| e.1 as usize) {
        type_ |= LOCALE_NOUSEROVERRIDE;
    }

    let key = type_ & 0xffff;

    if key == LOCALE_ILANGUAGE {
        let val = if locale.inotneutral != 0 { locale.ilanguage } else { locale.idefaultlanguage } as u32;
        return locale_return_number(val, type_, buffer);
    }
    if key == 0x0002 {
        return locale_return_string(&strings, locale.sengdisplayname, type_, buffer);
    }
    if key == LOCALE_SABBREVLANGNAME {
        return locale_return_string(&strings, locale.sabbrevlangname, type_, buffer);
    }
    if key == LOCALE_SNATIVELANGNAME {
        return locale_return_string(&strings, locale.snativelangname, type_, buffer);
    }
    if key == LOCALE_ICOUNTRY {
        return locale_return_number(locale.icountry as u32, type_, buffer);
    }
    if key == LOCALE_SLOCALIZEDCOUNTRYNAME {
        return locale_return_string(&strings, locale.sengcountry, type_, buffer);
    }
    if key == LOCALE_SABBREVCTRYNAME {
        return locale_return_string(&strings, locale.sabbrevctryname, type_, buffer);
    }
    if key == LOCALE_SNATIVECTRYNAME {
        return locale_return_string(&strings, locale.snativectryname, type_, buffer);
    }
    if key == LOCALE_IDEFAULTLANGUAGE {
        return locale_return_number(locale.idefaultlanguage as u32, type_, buffer);
    }
    if key == LOCALE_IDEFAULTCOUNTRY {
        return locale_return_number(locale.icountry as u32, type_, buffer);
    }
    if key == LOCALE_IDEFAULTCODEPAGE {
        let val = if locale.idefaultcodepage as u32 == CP_UTF8 { 437 } else { locale.idefaultcodepage as u32 };
        return locale_return_number(val, type_, buffer);
    }
    if key == LOCALE_SLIST { return locale_return_string(&strings, locale.slist, type_, buffer); }
    if key == LOCALE_IMEASURE { return locale_return_number(locale.imeasure as u32, type_, buffer); }
    if key == LOCALE_SDECIMAL { return locale_return_string(&strings, locale.sdecimal, type_, buffer); }
    if key == LOCALE_STHOUSAND { return locale_return_string(&strings, locale.sthousand, type_, buffer); }
    if key == LOCALE_SGROUPING { return locale_return_grouping(&strings, locale.sgrouping, type_, buffer); }
    if key == LOCALE_IDIGITS { return locale_return_number(locale.idigits as u32, type_, buffer); }
    if key == LOCALE_ILZERO { return locale_return_number(locale.ilzero as u32, type_, buffer); }
    if key == LOCALE_SNATIVEDIGITS { return locale_return_strarray_concat(&strings, locale.snativedigits, type_, buffer); }
    if key == LOCALE_SCURRENCY { return locale_return_string(&strings, locale.scurrency, type_, buffer); }
    if key == LOCALE_SINTLSYMBOL { return locale_return_string(&strings, locale.sintlsymbol, type_, buffer); }
    if key == LOCALE_SMONDECIMALSEP { return locale_return_string(&strings, locale.smondecimalsep, type_, buffer); }
    if key == LOCALE_SMONTHOUSANDSEP { return locale_return_string(&strings, locale.smonthousandsep, type_, buffer); }
    if key == LOCALE_SMONGROUPING { return locale_return_grouping(&strings, locale.smongrouping, type_, buffer); }
    if key == LOCALE_ICURRDIGITS || key == LOCALE_IINTLCURRDIGITS { return locale_return_number(locale.icurrdigits as u32, type_, buffer); }
    if key == LOCALE_ICURRENCY { return locale_return_number(locale.icurrency as u32, type_, buffer); }
    if key == LOCALE_INEGCURR { return locale_return_number(locale.inegcurr as u32, type_, buffer); }

    if key == 0x001d {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_SSHORTDATE | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let start = find_format(slice, &[b'd' as u16, b'M' as u16, b'y' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        let mut i = start;
        while i + 1 < slice.len() && slice[i + 1] == slice[i] { i += 1; }
        let end = find_format(&slice[i + 1..], &[b'd' as u16, b'M' as u16, b'y' as u16]).map(|p| p + i + 2).ok_or(NlsError::InvalidFlags(type_))?;
        return locale_return_data(&slice[i..end], end - i, type_, buffer);
    }
    if key == 0x001e {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_STIMEFORMAT | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let start = find_format(slice, &[b'H' as u16, b'h' as u16, b'm' as u16, b's' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        let mut i = start;
        while i + 1 < slice.len() && slice[i + 1] == slice[i] { i += 1; }
        let end = find_format(&slice[i + 1..], &[b'H' as u16, b'h' as u16, b'm' as u16, b's' as u16]).map(|p| p + i + 2).ok_or(NlsError::InvalidFlags(type_))?;
        return locale_return_data(&slice[i..end], end - i, type_, buffer);
    }
    if key == LOCALE_SSHORTDATE { return locale_return_strarray(&strings, locale.sshortdate, 0, type_, buffer); }
    if key == LOCALE_SLONGDATE { return locale_return_strarray(&strings, locale.slongdate, 0, type_, buffer); }
    if key == LOCALE_IDATE || key == LOCALE_ILDATE {
        let fmt = if key == LOCALE_IDATE { LOCALE_SSHORTDATE } else { LOCALE_SLONGDATE };
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, fmt | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let mut val = 0u32;
        let mut pos = 0;
        while pos < slice.len() {
            if let Some(p) = find_format(&slice[pos..], &[b'd' as u16, b'M' as u16, b'y' as u16]) {
                let ch = slice[pos + p];
                if ch == b'M' as u16 { break; }
                val = if ch == b'y' as u16 { 2 } else { 1 };
                pos += p + 1;
            } else { break; }
        }
        return locale_return_number(val, type_, buffer);
    }
    if key == LOCALE_ITIME {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_STIMEFORMAT | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let p = find_format(slice, &[b'H' as u16, b'h' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        return locale_return_number(u32::from(slice[p] == b'H' as u16), type_, buffer);
    }
    if key == LOCALE_ICENTURY {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_SSHORTDATE | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let p = find_format(slice, &[b'y' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        let four = slice.len() >= p + 4 && slice[p] == b'y' as u16 && slice[p+1] == b'y' as u16 && slice[p+2] == b'y' as u16 && slice[p+3] == b'y' as u16;
        return locale_return_number(u32::from(four), type_, buffer);
    }
    if key == LOCALE_ITLZERO {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_STIMEFORMAT | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let p = find_format(slice, &[b'H' as u16, b'h' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        return locale_return_number(u32::from(p + 1 < slice.len() && slice[p + 1] == slice[p]), type_, buffer);
    }
    if key == LOCALE_IDAYLZERO {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_SSHORTDATE | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let p = find_format(slice, &[b'd' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        return locale_return_number(u32::from(p + 1 < slice.len() && slice[p + 1] == b'd' as u16), type_, buffer);
    }
    if key == LOCALE_IMONLZERO {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_SSHORTDATE | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let p = find_format(slice, &[b'M' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        return locale_return_number(u32::from(p + 1 < slice.len() && slice[p + 1] == b'M' as u16), type_, buffer);
    }
    if key == LOCALE_S1159 { return locale_return_string(&strings, locale.s1159, type_, buffer); }
    if key == LOCALE_S2359 { return locale_return_string(&strings, locale.s2359, type_, buffer); }
    if (LOCALE_SDAYNAME1..=LOCALE_SDAYNAME1 + 6).contains(&key) {
        let idx = ((type_ & 0xffff) - LOCALE_SDAYNAME1 + 1) % 7;
        return locale_return_strarray(&strings, locale.sdayname, idx as u16, type_, buffer);
    }
    if (LOCALE_SABBREVDAYNAME1..=LOCALE_SABBREVDAYNAME1 + 6).contains(&key) {
        let idx = ((type_ & 0xffff) - LOCALE_SABBREVDAYNAME1 + 1) % 7;
        return locale_return_strarray(&strings, locale.sabbrevdayname, idx as u16, type_, buffer);
    }
    if (LOCALE_SMONTHNAME1..=LOCALE_SMONTHNAME1 + 11).contains(&key) {
        let pos = if type_ & LOCALE_RETURN_GENITIVE_NAMES != 0 && locale.sgenitivemonth != 0 { locale.sgenitivemonth } else { locale.smonthname };
        let idx = (type_ & 0xffff) - LOCALE_SMONTHNAME1;
        return locale_return_strarray(&strings, pos, idx as u16, type_, buffer);
    }
    if (LOCALE_SABBREVMONTHNAME1..=LOCALE_SABBREVMONTHNAME1 + 11).contains(&key) {
        let pos = if type_ & LOCALE_RETURN_GENITIVE_NAMES != 0 && locale.sabbrevgenitivemonth != 0 { locale.sabbrevgenitivemonth } else { locale.sabbrevmonthname };
        let idx = (type_ & 0xffff) - LOCALE_SABBREVMONTHNAME1;
        return locale_return_strarray(&strings, pos, idx as u16, type_, buffer);
    }
    if key == LOCALE_SPOSITIVESIGN { return locale_return_string(&strings, locale.spositivesign, type_, buffer); }
    if key == LOCALE_SNEGATIVESIGN { return locale_return_string(&strings, locale.snegativesign, type_, buffer); }

    if key == LOCALE_IPOSSIGNPOSN {
        let mut val_buf = [0u16; 2];
        get_locale_info_w(db, lcid, LOCALE_INEGCURR | LOCALE_RETURN_NUMBER | (type_ & LOCALE_NOUSEROVERRIDE), &mut val_buf)?;
        let val = u32::from_le_bytes([val_buf[0] as u8, (val_buf[0] >> 8) as u8, val_buf[1] as u8, (val_buf[1] >> 8) as u8]) as usize;
        return locale_return_number(IPOSSIGNPOSN[val.min(15)] as u32, type_, buffer);
    }
    if key == LOCALE_INEGSIGNPOSN {
        let mut val_buf = [0u16; 2];
        get_locale_info_w(db, lcid, LOCALE_INEGCURR | LOCALE_RETURN_NUMBER | (type_ & LOCALE_NOUSEROVERRIDE), &mut val_buf)?;
        let val = u32::from_le_bytes([val_buf[0] as u8, (val_buf[0] >> 8) as u8, val_buf[1] as u8, (val_buf[1] >> 8) as u8]) as usize;
        return locale_return_number(INEGSIGNPOSN[val.min(15)] as u32, type_, buffer);
    }
    if key == LOCALE_IPOSSYMPRECEDES {
        let mut val_buf = [0u16; 2];
        get_locale_info_w(db, lcid, LOCALE_ICURRENCY | LOCALE_RETURN_NUMBER | (type_ & LOCALE_NOUSEROVERRIDE), &mut val_buf)?;
        let val = u32::from_le_bytes([val_buf[0] as u8, (val_buf[0] >> 8) as u8, val_buf[1] as u8, (val_buf[1] >> 8) as u8]);
        return locale_return_number(u32::from(val & 1 == 0), type_, buffer);
    }
    if key == LOCALE_IPOSSEPBYSPACE {
        let mut val_buf = [0u16; 2];
        get_locale_info_w(db, lcid, LOCALE_ICURRENCY | LOCALE_RETURN_NUMBER | (type_ & LOCALE_NOUSEROVERRIDE), &mut val_buf)?;
        let val = u32::from_le_bytes([val_buf[0] as u8, (val_buf[0] >> 8) as u8, val_buf[1] as u8, (val_buf[1] >> 8) as u8]);
        return locale_return_number(u32::from(val & 2 != 0), type_, buffer);
    }
    if key == LOCALE_INEGSYMPRECEDES {
        let mut val_buf = [0u16; 2];
        get_locale_info_w(db, lcid, LOCALE_INEGCURR | LOCALE_RETURN_NUMBER | (type_ & LOCALE_NOUSEROVERRIDE), &mut val_buf)?;
        let val = u32::from_le_bytes([val_buf[0] as u8, (val_buf[0] >> 8) as u8, val_buf[1] as u8, (val_buf[1] >> 8) as u8]) as usize;
        return locale_return_number(INEGSYMPRECEDES[val.min(16)] as u32, type_, buffer);
    }
    if key == LOCALE_INEGSEPBYSPACE {
        let mut val_buf = [0u16; 2];
        get_locale_info_w(db, lcid, LOCALE_INEGCURR | LOCALE_RETURN_NUMBER | (type_ & LOCALE_NOUSEROVERRIDE), &mut val_buf)?;
        let val = u32::from_le_bytes([val_buf[0] as u8, (val_buf[0] >> 8) as u8, val_buf[1] as u8, (val_buf[1] >> 8) as u8]) as usize;
        return locale_return_number(u32::from(val >= 8), type_, buffer);
    }
    if key == LOCALE_FONTSIGNATURE {
        let pos = locale.fontsignature;
        let datalen = strings.word(pos) as usize;
        let mut data = vec![0u16; datalen];
        for (i, d) in data.iter_mut().enumerate().take(datalen) {
            *d = strings.wide_at(pos, i);
        }
        return locale_return_data(&data, datalen, type_, buffer);
    }
    if key == LOCALE_SISO639LANGNAME { return locale_return_string(&strings, locale.siso639langname, type_, buffer); }
    if key == LOCALE_SISO3166CTRYNAME { return locale_return_string(&strings, locale.siso3166ctryname, type_, buffer); }
    if key == LOCALE_IGEOID { return locale_return_number(locale.igeoid, type_, buffer); }
    if key == LOCALE_SNAME {
        if sort_id_from_lcid(lcid) != 0
            && let Some(entry) = db.find_lcid_index(lcid & !0x8000_0000) {
                return locale_return_string(&strings, entry.2 as u32, type_, buffer);
            }
        return locale_return_string(&strings, locale.sname, type_, buffer);
    }
    if key == LOCALE_SDURATION { return locale_return_strarray(&strings, locale.sduration, 0, type_, buffer); }
    if key == LOCALE_SKEYBOARDSTOINSTALL { return locale_return_string(&strings, locale.skeyboardstoinstall, type_, buffer); }
    if (LOCALE_SSHORTESTDAYNAME1..=LOCALE_SSHORTESTDAYNAME1 + 6).contains(&key) {
        let idx = ((type_ & 0xffff) - LOCALE_SSHORTESTDAYNAME1 + 1) % 7;
        return locale_return_strarray(&strings, locale.sshortestdayname, idx as u16, type_, buffer);
    }
    if key == LOCALE_SISO639LANGNAME2 { return locale_return_string(&strings, locale.siso639langname2, type_, buffer); }
    if key == LOCALE_SISO3166CTRYNAME2 { return locale_return_string(&strings, locale.siso3166ctryname2, type_, buffer); }
    if key == LOCALE_SNAN { return locale_return_string(&strings, locale.snan, type_, buffer); }
    if key == LOCALE_SPOSINFINITY { return locale_return_string(&strings, locale.sposinfinity, type_, buffer); }
    if key == LOCALE_SNEGINFINITY { return locale_return_string(&strings, locale.sneginfinity, type_, buffer); }
    if key == LOCALE_SSCRIPTS { return locale_return_string(&strings, locale.sscripts, type_, buffer); }
    if key == LOCALE_SPARENT { return locale_return_string(&strings, locale.sparent, type_, buffer); }
    if key == LOCALE_SCONSOLEFALLBACKNAME { return locale_return_string(&strings, locale.sconsolefallbackname, type_, buffer); }
    if key == 0x006f { return locale_return_string(&strings, locale.senglanguage, type_, buffer); }
    if key == LOCALE_IREADINGLAYOUT { return locale_return_number(locale.ireadinglayout as u32, type_, buffer); }
    if key == LOCALE_INEUTRAL { return locale_return_number(u32::from(locale.inotneutral == 0), type_, buffer); }
    if key == LOCALE_SENGLISHDISPLAYNAME { return locale_return_string(&strings, locale.sengdisplayname, type_, buffer); }
    if key == LOCALE_SNATIVEDISPLAYNAME { return locale_return_string(&strings, locale.snativedisplayname, type_, buffer); }
    if key == LOCALE_INEGATIVEPERCENT { return locale_return_number(locale.inegativepercent as u32, type_, buffer); }
    if key == LOCALE_IPOSITIVEPERCENT { return locale_return_number(locale.ipositivepercent as u32, type_, buffer); }
    if key == LOCALE_SPERCENT { return locale_return_string(&strings, locale.spercent, type_, buffer); }
    if key == LOCALE_SPERMILLE { return locale_return_data(&SPERMILLE, SPERMILLE.len(), type_, buffer); }
    if key == LOCALE_SMONTHDAY { return locale_return_strarray(&strings, locale.smonthday, 0, type_, buffer); }
    if key == LOCALE_SSHORTTIME { return locale_return_strarray(&strings, locale.sshorttime, 0, type_, buffer); }
    if key == LOCALE_SOPENTYPELANGUAGETAG { return locale_return_string(&strings, locale.sopentypelanguagetag, type_, buffer); }
    if key == LOCALE_SSORTLOCALE {
        if sort_id_from_lcid(lcid) != 0
            && let Some(entry) = db.find_lcid_index(lcid & !0x8000_0000) {
                return locale_return_string(&strings, entry.2 as u32, type_, buffer);
            }
        return locale_return_string(&strings, locale.ssortlocale, type_, buffer);
    }
    if key == LOCALE_SRELATIVELONGDATE { return locale_return_string(&strings, locale.srelativelongdate, type_, buffer); }
    if key == 0x007d { return locale_return_number(0, type_, buffer); }
    if key == LOCALE_SSHORTESTAM { return locale_return_string(&strings, locale.sshortestam, type_, buffer); }
    if key == LOCALE_SSHORTESTPM { return locale_return_string(&strings, locale.sshortestpm, type_, buffer); }
    if key == LOCALE_SENGLANGUAGE { return locale_return_string(&strings, locale.senglanguage, type_, buffer); }
    if key == LOCALE_SENGCOUNTRY { return locale_return_string(&strings, locale.sengcountry, type_, buffer); }
    if key == LOCALE_STIMEFORMAT { return locale_return_strarray(&strings, locale.stimeformat, 0, type_, buffer); }
    if key == LOCALE_IDEFAULTANSICODEPAGE {
        let val = if locale.idefaultansicodepage as u32 == CP_UTF8 { 1252 } else { locale.idefaultansicodepage as u32 };
        return locale_return_number(val, type_, buffer);
    }
    if key == LOCALE_ITIMEMARKPOSN {
        let mut tmp = [0u16; 80];
        let n = get_locale_info_w(db, lcid, LOCALE_STIMEFORMAT | (type_ & LOCALE_NOUSEROVERRIDE), &mut tmp)?;
        let slice = &tmp[..n];
        let p = find_format(slice, &[b'H' as u16, b'h' as u16, b'm' as u16, b's' as u16, b't' as u16]).ok_or(NlsError::InvalidFlags(type_))?;
        return locale_return_number(u32::from(slice[p] == b't' as u16), type_, buffer);
    }
    if key == LOCALE_SYEARMONTH { return locale_return_strarray(&strings, locale.syearmonth, 0, type_, buffer); }
    if key == LOCALE_SENGCURRNAME { return locale_return_string(&strings, locale.sengcurrname, type_, buffer); }
    if key == LOCALE_SNATIVECURRNAME { return locale_return_string(&strings, locale.snativecurrname, type_, buffer); }
    if key == LOCALE_ICALENDARTYPE { return locale_return_number(strings.word(locale.scalendartype + 1) as u32, type_, buffer); }
    if key == LOCALE_IPAPERSIZE { return locale_return_number(locale.ipapersize as u32, type_, buffer); }
    if key == LOCALE_IOPTIONALCALENDAR { return locale_return_number(strings.word(locale.scalendartype + 2) as u32, type_, buffer); }
    if key == LOCALE_IFIRSTDAYOFWEEK { return locale_return_number(((locale.ifirstdayofweek as u32) + 6) % 7, type_, buffer); }
    if key == LOCALE_IFIRSTWEEKOFYEAR { return locale_return_number(locale.ifirstweekofyear as u32, type_, buffer); }
    if key == LOCALE_SMONTHNAME13 {
        let pos = if type_ & LOCALE_RETURN_GENITIVE_NAMES != 0 && locale.sgenitivemonth != 0 { locale.sgenitivemonth } else { locale.smonthname };
        return locale_return_strarray(&strings, pos, 12, type_, buffer);
    }
    if key == LOCALE_SABBREVMONTHNAME13 {
        let pos = if type_ & LOCALE_RETURN_GENITIVE_NAMES != 0 && locale.sabbrevgenitivemonth != 0 { locale.sabbrevgenitivemonth } else { locale.sabbrevmonthname };
        return locale_return_strarray(&strings, pos, 12, type_, buffer);
    }
    if key == LOCALE_INEGNUMBER { return locale_return_number(locale.inegnumber as u32, type_, buffer); }
    if key == LOCALE_IDEFAULTMACCODEPAGE {
        let val = if locale.idefaultmaccodepage as u32 == CP_UTF8 { 10000 } else { locale.idefaultmaccodepage as u32 };
        return locale_return_number(val, type_, buffer);
    }
    if key == LOCALE_IDEFAULTEBCDICCODEPAGE { return locale_return_number(locale.idefaultebcdiccodepage as u32, type_, buffer); }
    if key == LOCALE_SSORTNAME {
        let sort = get_locale_sortname(lcid);
        let wide: Vec<u16> = sort.encode_utf16().chain(std::iter::once(0)).collect();
        return locale_return_data(&wide, wide.len(), type_, buffer);
    }
    if key == LOCALE_IDIGITSUBSTITUTION { return locale_return_number(locale.idigitsubstitution as u32, type_, buffer); }

    Err(NlsError::InvalidFlags(type_))
}
