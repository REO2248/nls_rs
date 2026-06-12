
#[derive(Debug, Clone)]
pub struct NlsConfig {
    pub user_locale: Option<String>,
    pub ansi_codepage: u16,
    pub oem_codepage: u16,
    pub load_locale: bool,
    pub load_normalize: bool,
    pub load_sort: bool,
}

impl Default for NlsConfig {
    fn default() -> Self {
        Self::encoding_cp1252()
    }
}

impl NlsConfig {
    pub fn encoding_cp1252() -> Self {
        Self {
            user_locale: None,
            ansi_codepage: 1252,
            oem_codepage: 437,
            load_locale: false,
            load_normalize: true,
            load_sort: false,
        }
    }

    pub fn full() -> Self {
        Self {
            load_locale: true,
            load_normalize: true,
            load_sort: true,
            ..Self::encoding_cp1252()
        }
    }
}
