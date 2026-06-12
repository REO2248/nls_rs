use std::sync::Arc;

use crate::error::NlsResult;
use crate::nls::loader::NlsLoader;
use crate::types::WideChar;

pub struct CaseTable {
    pub upper: Vec<u16>,
    pub lower: Vec<u16>,
}

impl CaseTable {
    pub fn load(loader: &NlsLoader) -> NlsResult<Arc<Self>> {
        let data = loader.load_casemap()?;
        let words = bytes_to_u16_le(&data)?;
        if words.len() < 4 {
            return Ok(Arc::new(Self {
                upper: Vec::new(),
                lower: Vec::new(),
            }));
        }
        let lower_off = words[1] as usize + 2;
        let upper_off = 2;
        Ok(Arc::new(Self {
            upper: words[upper_off..lower_off].to_vec(),
            lower: words[lower_off..].to_vec(),
        }))
    }

    pub fn map(&self, table: &[u16], ch: WideChar) -> WideChar {
        if table.len() < 0x1100 {
            return ch;
        }
        let idx0 = (ch >> 8) as usize;
        let idx1 = ((ch >> 4) & 0x0f) as usize;
        let idx2 = (ch & 0x0f) as usize;
        ch.wrapping_add(table[table[table[idx0] as usize + idx1] as usize + idx2])
    }

    pub fn upcase(&self, ch: WideChar) -> WideChar {
        if self.upper.is_empty() {
            return ch;
        }
        self.map(&self.upper, ch)
    }

    pub fn downcase(&self, ch: WideChar) -> WideChar {
        if self.lower.is_empty() {
            return ch;
        }
        self.map(&self.lower, ch)
    }
}

fn bytes_to_u16_le(data: &[u8]) -> NlsResult<Vec<u16>> {
    if !data.len().is_multiple_of(2) {
        return Err(crate::error::NlsError::NlsFileCorrupt("odd byte length".into()));
    }
    Ok(data
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect())
}
