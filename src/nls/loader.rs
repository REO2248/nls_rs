use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::error::{NlsError, NlsResult};
use crate::nls::codepage::CodePageTable;
use crate::nls::store::{NlsBytes, NlsStore};
use crate::types::{NLS_SECTION_CASEMAP, NLS_SECTION_CODEPAGE, NLS_SECTION_NORMALIZE, NLS_SECTION_SORTKEYS};

pub struct NlsLoader {
    store: NlsStore,
    bytes_cache: Mutex<HashMap<String, NlsBytes>>,
    codepage_cache: Mutex<HashMap<u32, Arc<CodePageTable>>>,
}

impl NlsLoader {
    pub fn new(store: NlsStore) -> Self {
        Self {
            store,
            bytes_cache: Mutex::new(HashMap::new()),
            codepage_cache: Mutex::new(HashMap::new()),
        }
    }

    #[cfg(feature = "fs")]
    pub fn from_dir(base_dir: impl AsRef<std::path::Path>) -> Self {
        Self::new(NlsStore::from_dir(base_dir))
    }

    pub fn store(&self) -> &NlsStore {
        &self.store
    }

    pub fn load_file(&self, name: &str) -> NlsResult<NlsBytes> {
        let mut cache = self.bytes_cache.lock().unwrap();
        if let Some(m) = cache.get(name) {
            return Ok(Arc::clone(m));
        }
        let arc = self.store.get(name)?;
        cache.insert(name.to_string(), Arc::clone(&arc));
        Ok(arc)
    }

    pub fn inject_file(&self, name: impl Into<String>, data: Vec<u8>) {
        let name = name.into();
        let arc = Arc::new(data);
        self.bytes_cache.lock().unwrap().insert(name, arc);
    }

    pub fn load_codepage(&self, cp: u32) -> NlsResult<Arc<CodePageTable>> {
        if cp == 65001 || cp == 65000 {
            let table = Arc::new(CodePageTable::builtin(cp)?);
            return Ok(table);
        }
        let mut cache = self.codepage_cache.lock().unwrap();
        if let Some(t) = cache.get(&cp) {
            return Ok(Arc::clone(t));
        }
        let name = format!("c_{cp:03}.nls");
        let data = self.load_file(&name)?;
        let table = Arc::new(CodePageTable::parse_owned(data)?);
        cache.insert(cp, Arc::clone(&table));
        Ok(table)
    }

    pub fn load_locale(&self) -> NlsResult<NlsBytes> {
        self.load_file("locale.nls")
    }

    pub fn load_casemap(&self) -> NlsResult<NlsBytes> {
        self.load_file("l_intl.nls")
    }

    pub fn load_normalize(&self, form: u32) -> NlsResult<NlsBytes> {
        let name = match form {
            1 => "normnfc.nls",
            2 => "normnfd.nls",
            5 => "normnfkc.nls",
            6 => "normnfkd.nls",
            13 => "normidna.nls",
            _ => return Err(NlsError::InvalidParameter),
        };
        self.load_file(name)
    }

    pub fn load_sortdefault(&self) -> NlsResult<NlsBytes> {
        self.load_file("sortdefault.nls")
    }
}

pub fn nls_filename(section_type: u32, id: u32) -> Option<String> {
    match section_type {
        NLS_SECTION_SORTKEYS if id == 0 => Some("sortdefault.nls".into()),
        NLS_SECTION_CASEMAP if id == 0 => Some("l_intl.nls".into()),
        NLS_SECTION_CODEPAGE => Some(format!("c_{id:03}.nls")),
        NLS_SECTION_NORMALIZE => match id {
            1 => Some("normnfc.nls".into()),
            2 => Some("normnfd.nls".into()),
            5 => Some("normnfkc.nls".into()),
            6 => Some("normnfkd.nls".into()),
            13 => Some("normidna.nls".into()),
            _ => None,
        },
        _ => None,
    }
}
