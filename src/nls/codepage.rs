use crate::error::{NlsError, NlsResult};
use crate::nls::store::NlsBytes;

pub struct CodePageTable {
    pub code_page: u16,
    pub max_char_size: u16,
    pub default_char: u16,
    pub uni_default_char: u16,
    pub trans_default_char: u8,
    pub trans_uni_default_char: u16,
    pub lead_byte: [u8; 12],
    pub is_dbcs: bool,
    mb_to_unicode: Vec<u16>,
    mb_to_unicode_glyph: Option<Vec<u16>>,
    unicode_to_mb: UnicodeToMb,
    dbcs_lead_offsets: Option<Vec<u16>>,
    dbcs_data: Option<Vec<u16>>,
}

enum UnicodeToMb {
    SingleByte(Vec<u8>),
    DoubleByte(Vec<u16>),
}

impl CodePageTable {
    pub fn builtin(cp: u32) -> NlsResult<Self> {
        match cp {
            65001 => Ok(Self {
                code_page: 65001,
                max_char_size: 4,
                default_char: b'?' as u16,
                uni_default_char: 0xfffd,
                trans_default_char: b'?',
                trans_uni_default_char: b'?' as u16,
                lead_byte: [0; 12],
                is_dbcs: false,
                mb_to_unicode: Vec::new(),
                mb_to_unicode_glyph: None,
                unicode_to_mb: UnicodeToMb::SingleByte(Vec::new()),
                dbcs_lead_offsets: None,
                dbcs_data: None,
            }),
            65000 => Ok(Self {
                code_page: 65000,
                max_char_size: 5,
                default_char: b'?' as u16,
                uni_default_char: 0xfffd,
                trans_default_char: b'?',
                trans_uni_default_char: b'?' as u16,
                lead_byte: [0; 12],
                is_dbcs: false,
                mb_to_unicode: Vec::new(),
                mb_to_unicode_glyph: None,
                unicode_to_mb: UnicodeToMb::SingleByte(Vec::new()),
                dbcs_lead_offsets: None,
                dbcs_data: None,
            }),
            _ => Err(NlsError::InvalidCodePage(cp)),
        }
    }

    pub fn parse_owned(data: NlsBytes) -> NlsResult<Self> {
        let table = Self::parse(&data)?;
        Ok(table)
    }

    pub fn parse(data: &[u8]) -> NlsResult<Self> {
        let words = bytes_to_u16_le(data)?;
        if words.len() < 13 {
            return Err(NlsError::NlsFileCorrupt("header too short".into()));
        }

        let hdr_size = words[0] as usize;
        if hdr_size < 13 || hdr_size * 2 > data.len() {
            return Err(NlsError::NlsFileCorrupt("invalid header size".into()));
        }

        let code_page = words[1];
        if code_page == 65001 {
            return Self::builtin(65001);
        }

        let max_char_size = words[2];
        let default_char = words[3];
        let uni_default_char = words[4];
        let trans_default_char = words[5] as u8;
        let trans_uni_default_char = words[6];

        let mut lead_byte = [0u8; 12];
        for i in 0..6 {
            lead_byte[i * 2] = (words[7 + i] & 0xff) as u8;
            lead_byte[i * 2 + 1] = (words[7 + i] >> 8) as u8;
        }

        let mut ptr = hdr_size;
        if ptr + 1 >= words.len() {
            return Err(NlsError::NlsFileCorrupt("truncated at cp2uni offset".into()));
        }
        let uni2cp_offset_words = words[ptr] as usize;
        ptr += 1;

        if ptr + 256 > words.len() {
            return Err(NlsError::NlsFileCorrupt("truncated mb_to_unicode".into()));
        }
        let mb_to_unicode: Vec<u16> = words[ptr..ptr + 256].to_vec();
        ptr += 256;

        let mut mb_to_unicode_glyph = None;
        if ptr < words.len() {
            let marker = words[ptr];
            ptr += 1;
            if marker == 256 {
                if ptr + 256 > words.len() {
                    return Err(NlsError::NlsFileCorrupt("truncated glyph table".into()));
                }
                mb_to_unicode_glyph = Some(words[ptr..ptr + 256].to_vec());
                ptr += 256;
            } else if marker > 0 {
                if ptr + marker as usize > words.len() {
                    return Err(NlsError::NlsFileCorrupt("truncated skip".into()));
                }
                ptr += marker as usize;
            }
        }

        let mut is_dbcs = false;
        let mut dbcs_lead_offsets = None;

        let uni2cp_word_idx = hdr_size + uni2cp_offset_words;
        if ptr < uni2cp_word_idx {
            let num_ranges = words[ptr];
            if num_ranges != 0 {
                is_dbcs = true;
                let dbcs_start = ptr + 1;
                if dbcs_start < uni2cp_word_idx {
                    dbcs_lead_offsets = Some(words[dbcs_start..uni2cp_word_idx].to_vec());
                }
            }
        }

        if uni2cp_word_idx + 1 >= words.len() {
            return Err(NlsError::NlsFileCorrupt("truncated uni2cp".into()));
        }
        let format = words[uni2cp_word_idx];
        let byte_offset = (uni2cp_word_idx + 1) * 2;

        let unicode_to_mb = if format == 0 {
            if byte_offset + 65536 > data.len() {
                return Err(NlsError::NlsFileCorrupt("truncated uni2cp bytes".into()));
            }
            UnicodeToMb::SingleByte(data[byte_offset..byte_offset + 65536].to_vec())
        } else {
            let u16_start = uni2cp_word_idx + 1;
            if u16_start + 65536 > words.len() {
                return Err(NlsError::NlsFileCorrupt("truncated uni2cp words".into()));
            }
            UnicodeToMb::DoubleByte(words[u16_start..u16_start + 65536].to_vec())
        };

        Ok(CodePageTable {
            code_page,
            max_char_size,
            default_char,
            uni_default_char,
            trans_default_char,
            trans_uni_default_char,
            lead_byte,
            is_dbcs,
            mb_to_unicode,
            mb_to_unicode_glyph,
            unicode_to_mb,
            dbcs_lead_offsets,
            dbcs_data: None,
        })
    }

    pub fn is_utf8(&self) -> bool {
        self.code_page == 65001
    }

    pub fn mb_to_unicode_table(&self, use_glyphs: bool) -> &[u16] {
        if use_glyphs
            && let Some(ref g) = self.mb_to_unicode_glyph {
                return g;
            }
        &self.mb_to_unicode
    }

    pub fn unicode_to_mb_byte(&self, ch: u16) -> u8 {
        match &self.unicode_to_mb {
            UnicodeToMb::SingleByte(t) => *t.get(ch as usize).unwrap_or(&0),
            UnicodeToMb::DoubleByte(t) => *t.get(ch as usize).unwrap_or(&0) as u8,
        }
    }

    pub fn unicode_to_mb_word(&self, ch: u16) -> u16 {
        match &self.unicode_to_mb {
            UnicodeToMb::SingleByte(t) => *t.get(ch as usize).unwrap_or(&0) as u16,
            UnicodeToMb::DoubleByte(t) => *t.get(ch as usize).unwrap_or(&0),
        }
    }

    pub fn dbcs_lead_offset(&self, lead: u8) -> Option<u16> {
        self.dbcs_lead_offsets.as_ref().and_then(|o| {
            let off = o[lead as usize];
            if off != 0 { Some(off) } else { None }
        })
    }

    pub fn dbcs_lookup(&self, offset: u16, trail: u8) -> u16 {
        let table = self
            .dbcs_data
            .as_ref()
            .or(self.dbcs_lead_offsets.as_ref());
        if let Some(table) = table {
            let idx = offset as usize + trail as usize;
            if idx < table.len() {
                return table[idx];
            }
        }
        self.uni_default_char
    }

    pub fn has_glyphs(&self) -> bool {
        self.mb_to_unicode_glyph.is_some()
    }
}

fn bytes_to_u16_le(data: &[u8]) -> NlsResult<Vec<u16>> {
    if !data.len().is_multiple_of(2) {
        return Err(NlsError::NlsFileCorrupt("odd byte length".into()));
    }
    Ok(data
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect())
}
