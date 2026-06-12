use std::collections::HashMap;
use std::sync::Arc;

use crate::error::{NlsError, NlsResult};
use crate::nls::loader::NlsLoader;
use crate::nls::locale_data::NlsLocaleData;
use crate::types::Lcid;

pub type LcidIndexEntry = (Lcid, u16, u16);
pub type LcnameIndexEntry = (u16, u16, Lcid);

#[derive(Debug, Clone)]
pub struct LocaleEntry {
    pub lcid: Lcid,
    pub name: String,
    pub sparent: String,
    pub sort_id: u16,
    pub default_ansi_codepage: u16,
    pub default_oem_codepage: u16,
    pub default_mac_codepage: u16,
    pub default_language: u16,
    pub unique_lcid: u16,
}

#[derive(Debug, Clone)]
pub struct CharmapTables {
    tables: Vec<Vec<u16>>,
}

impl CharmapTables {
    pub fn empty() -> Self {
        Self { tables: Vec::new() }
    }

    pub fn hiragana(&self) -> &[u16] { self.get(2) }
    pub fn katakana(&self) -> &[u16] { self.get(3) }
    pub fn halfwidth(&self) -> &[u16] { self.get(4) }
    pub fn fullwidth(&self) -> &[u16] { self.get(5) }
    pub fn traditional(&self) -> &[u16] { self.get(6) }
    pub fn simplified(&self) -> &[u16] { self.get(7) }

    fn get(&self, idx: usize) -> &[u16] {
        self.tables.get(idx).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

pub struct LocaleDatabase {
    entries: Vec<LocaleEntry>,
    by_lcid: HashMap<Lcid, usize>,
    _by_name: HashMap<String, usize>,
    system_lcid: Lcid,
    user_lcid: Lcid,
    strings: Arc<Vec<u8>>,
    locales: Vec<NlsLocaleData>,
    lcids_index: Vec<LcidIndexEntry>,
    lcnames_index: Vec<LcnameIndexEntry>,
}

impl LocaleDatabase {
    pub fn minimal() -> Self {
        let entry = LocaleEntry {
            lcid: 1033,
            name: "en-US".into(),
            sparent: "en".into(),
            sort_id: 0,
            default_ansi_codepage: 1252,
            default_oem_codepage: 437,
            default_mac_codepage: 10000,
            default_language: 0x0409,
            unique_lcid: 0x0409,
        };
        let mut by_lcid = HashMap::new();
        let mut _by_name: HashMap<String, usize> = HashMap::new();
        by_lcid.insert(1033, 0);
        _by_name.insert("en-us".into(), 0);
        let locale_data = NlsLocaleData {
            ilanguage: 0x0409,
            unique_lcid: 0x0409,
            idefaultansicodepage: 1252,
            idefaultcodepage: 437,
            idefaultmaccodepage: 10000,
            idefaultebcdiccodepage: 37,
            igeoid: 244,
            ..NlsLocaleData::default()
        };
        Self {
            entries: vec![entry],
            by_lcid,
            _by_name,
            system_lcid: 1033,
            user_lcid: 1033,
            strings: Arc::new(Vec::new()),
            locales: vec![locale_data],
            lcids_index: vec![(1033, 0, 0)],
            lcnames_index: Vec::new(),
        }
    }

    pub fn load(loader: &NlsLoader) -> NlsResult<Self> {
        let data = loader.load_locale()?;
        Self::parse(&data)
    }

    fn parse(data: &[u8]) -> NlsResult<Self> {
        if data.len() < 0x20 {
            return Err(NlsError::NlsFileCorrupt("locale.nls too small".into()));
        }

        let locales_off = u32::from_le_bytes(data[0x10..0x14].try_into().unwrap()) as usize;
        if locales_off + 0x44 > data.len() {
            return Err(NlsError::NlsFileCorrupt("bad locales offset".into()));
        }

        let hdr = &data[locales_off..];
        let nb_lcids = u16::from_le_bytes([hdr[0x1e], hdr[0x1f]]) as usize;
        let nb_locales = u16::from_le_bytes([hdr[0x20], hdr[0x21]]) as usize;
        let locale_size = u16::from_le_bytes([hdr[0x22], hdr[0x23]]) as usize;
        let locales_arr_off = u32::from_le_bytes(hdr[0x24..0x28].try_into().unwrap()) as usize;
        let nb_lcnames = u16::from_le_bytes([hdr[0x28], hdr[0x29]]) as usize;
        let lcids_off = u32::from_le_bytes(hdr[0x2c..0x30].try_into().unwrap()) as usize;
        let lcnames_off = u32::from_le_bytes(hdr[0x30..0x34].try_into().unwrap()) as usize;
        let strings_off = u32::from_le_bytes(hdr[0x40..0x44].try_into().unwrap()) as usize;

        let strings_base = locales_off + strings_off;
        let strings_blob: Arc<Vec<u8>> = Arc::new(
            data.get(strings_base..)
                .ok_or_else(|| NlsError::NlsFileCorrupt("strings out of range".into()))?
                .to_vec(),
        );
        let _strings = strings_blob.as_slice();

        let locales_arr_base = locales_off + locales_arr_off;
        let mut locales = Vec::with_capacity(nb_locales.max(1));
        for i in 0..nb_locales {
            let locale_off = locales_arr_base + i * locale_size;
            if let Some(loc) = NlsLocaleData::parse(data, locale_off) {
                locales.push(loc);
            }
        }

        let mut lcids_index = Vec::with_capacity(nb_lcids);
        let lcids_base = locales_off + lcids_off;
        for i in 0..nb_lcids {
            let idx_off = lcids_base + i * 8;
            if idx_off + 8 > data.len() {
                break;
            }
            let lcid = u32::from_le_bytes(data[idx_off..idx_off + 4].try_into().unwrap());
            let locale_idx = u16::from_le_bytes([data[idx_off + 4], data[idx_off + 5]]);
            let name_off = u16::from_le_bytes([data[idx_off + 6], data[idx_off + 7]]);
            lcids_index.push((lcid, locale_idx, name_off));
        }

        let mut lcnames_index = Vec::with_capacity(nb_lcnames);
        let lcnames_base = locales_off + lcnames_off;
        for i in 0..nb_lcnames {
            let idx_off = lcnames_base + i * 8;
            if idx_off + 8 > data.len() {
                break;
            }
            let name_off = u16::from_le_bytes([data[idx_off], data[idx_off + 1]]);
            let locale_idx = u16::from_le_bytes([data[idx_off + 2], data[idx_off + 3]]);
            let lcid = u32::from_le_bytes(data[idx_off + 4..idx_off + 8].try_into().unwrap());
            lcnames_index.push((name_off, locale_idx, lcid));
        }

        let mut entries = Vec::new();
        let mut by_lcid = HashMap::new();
        let _by_name: HashMap<String, usize> = HashMap::new();

        for i in 0..nb_lcids {
            let idx_off = lcids_base + i * 8;
            if idx_off + 8 > data.len() {
                break;
            }
            let lcid = u32::from_le_bytes(data[idx_off..idx_off + 4].try_into().unwrap());
            let locale_idx = u16::from_le_bytes([data[idx_off + 4], data[idx_off + 5]]) as usize;

            let locale_off = locales_arr_base + locale_idx * locale_size;
            if locale_off + 0x74 > data.len() {
                continue;
            }

            let idefaultansicodepage = u16::from_le_bytes([data[locale_off + 0x6e], data[locale_off + 0x6f]]);
            let idefaultcodepage = u16::from_le_bytes([data[locale_off + 0x70], data[locale_off + 0x71]]);
            let idefaultmaccodepage = u16::from_le_bytes([data[locale_off + 0x72], data[locale_off + 0x73]]);
            let idefaultlanguage = u16::from_le_bytes([data[locale_off + 0x6c], data[locale_off + 0x6d]]);
            let unique_lcid = u16::from_le_bytes([data[locale_off + 0x0a], data[locale_off + 0x0b]]);

            let entry = LocaleEntry {
                lcid,
                name: String::new(),
                sparent: String::new(),
                sort_id: crate::types::casemap_ascii(((lcid >> 16) & 0x0f) as u16),
                default_ansi_codepage: idefaultansicodepage,
                default_oem_codepage: idefaultcodepage,
                default_mac_codepage: idefaultmaccodepage,
                default_language: idefaultlanguage,
                unique_lcid,
            };
            let idx = entries.len();
            by_lcid.insert(entry.lcid, idx);
            entries.push(entry);
        }

        let system_lcid = entries.iter().find(|e| e.lcid == 1033).map(|e| e.lcid)
            .or_else(|| entries.first().map(|e| e.lcid))
            .unwrap_or(1033);

        Ok(Self {
            entries,
            by_lcid,
            _by_name,
            system_lcid,
            user_lcid: system_lcid,
            strings: strings_blob,
            locales,
            lcids_index,
            lcnames_index,
        })
    }

    pub fn find_lcid(&self, lcid: Lcid) -> Option<&LocaleEntry> {
        self.by_lcid.get(&lcid).map(|&i| &self.entries[i])
    }

    pub fn entries(&self) -> &[LocaleEntry] {
        &self.entries
    }

    pub fn system_lcid(&self) -> Lcid {
        self.system_lcid
    }

    pub fn user_lcid(&self) -> Lcid {
        self.user_lcid
    }

    pub fn strings(&self) -> &[u8] {
        self.strings.as_slice()
    }

    pub fn locale_data(&self, idx: usize) -> Option<&NlsLocaleData> {
        self.locales.get(idx)
    }

    pub fn find_lcid_index(&self, lcid: Lcid) -> Option<&LcidIndexEntry> {
        self.lcids_index.iter().find(|e| e.0 == lcid)
    }

    pub fn lcids_index(&self) -> &[LcidIndexEntry] {
        &self.lcids_index
    }

    pub fn lcnames_index(&self) -> &[LcnameIndexEntry] {
        &self.lcnames_index
    }
}
