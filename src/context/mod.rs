pub mod codepage_cache;
pub mod config;
pub mod nls_tables;

use crate::nls::codepage::CodePageTable;
use crate::nls::loader::NlsLoader;
use crate::nls::locale::LocaleDatabase;
use crate::nls::normalize_nls::NormTable;
use crate::nls::sort::SortTable;
use crate::nls::store::NlsStore;
use std::sync::Arc;

use crate::error::NlsResult;
use crate::types::CodePage;

pub use config::NlsConfig;
pub use nls_tables::NlsTables;

pub struct NlsContext {
    pub loader: NlsLoader,
    pub locale: LocaleDatabase,
    pub norm_table: Arc<NormTable>,
    pub sort_table: Option<Arc<SortTable>>,
}

impl NlsContext {
    #[cfg(feature = "fs")]
    pub fn from_nls_dir(dir: impl AsRef<std::path::Path>) -> NlsResult<Self> {
        Self::from_store(NlsStore::from_dir(dir), NlsConfig::full())
    }

    pub fn from_memory(files: std::collections::HashMap<String, Vec<u8>>, config: NlsConfig) -> NlsResult<Self> {
        Self::from_store(NlsStore::memory(files), config)
    }

    pub fn from_store(store: NlsStore, config: NlsConfig) -> NlsResult<Self> {
        let loader = NlsLoader::new(store);
        let locale = if config.load_locale {
            LocaleDatabase::load(&loader)?
        } else {
            LocaleDatabase::minimal()
        };
        let norm_table = NormTable::empty();
        let sort_table = if config.load_sort {
            Some(SortTable::load(&loader)?)
        } else {
            None
        };
        Ok(Self {
            loader,
            locale,
            norm_table,
            sort_table,
        })
    }

    pub fn resolve_codepage(&self, cp: CodePage) -> NlsResult<Arc<CodePageTable>> {
        self.loader.load_codepage(cp.0)
    }

    pub fn norm_table(&self) -> &NormTable {
        &self.norm_table
    }

    pub fn sort_table(&self) -> Option<&SortTable> {
        self.sort_table.as_deref()
    }
}
