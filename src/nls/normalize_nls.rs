use std::sync::Arc;

use crate::error::{NlsError, NlsResult};
use crate::nls::loader::NlsLoader;

#[derive(Clone)]
pub struct NormTable {
    words: Vec<u16>,
    pub form: u16,
    pub len_factor: u16,
    pub decomp_size: u16,
    pub comp_size: u16,
    pub classes: u16,
    pub props_level1: u16,
    pub props_level2: u16,
    pub decomp_hash: u16,
    pub decomp_map: u16,
    pub decomp_seq: u16,
    pub comp_hash: u16,
    pub comp_seq: u16,
}

impl NormTable {
    pub fn empty() -> Arc<Self> {
        Arc::new(Self {
            words: Vec::new(),
            form: 0,
            len_factor: 0,
            decomp_size: 0,
            comp_size: 0,
            classes: 0,
            props_level1: 0,
            props_level2: 0,
            decomp_hash: 0,
            decomp_map: 0,
            decomp_seq: 0,
            comp_hash: 0,
            comp_seq: 0,
        })
    }

    pub fn load(loader: &NlsLoader, form: u32) -> NlsResult<Arc<Self>> {
        let data = loader.load_normalize(form)?;
        let words = bytes_to_u16_le(&data)?;
        if words.len() < 0x22 {
            return Err(NlsError::NlsFileCorrupt("norm table too small".into()));
        }
        Ok(Arc::new(Self {
            words: words.clone(),
            form: words[0x14],
            len_factor: words[0x15],
            decomp_size: words[0x17],
            comp_size: words[0x18],
            classes: words[0x1a],
            props_level1: words[0x1b],
            props_level2: words[0x1c],
            decomp_hash: words[0x1d],
            decomp_map: words[0x1e],
            decomp_seq: words[0x1f],
            comp_hash: words[0x20],
            comp_seq: words[0x21],
        }))
    }

    pub fn words(&self) -> &[u16] {
        &self.words
    }

    pub fn is_loaded(&self) -> bool {
        !self.words.is_empty()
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
