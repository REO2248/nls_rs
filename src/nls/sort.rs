use std::sync::Arc;

use crate::error::{NlsError, NlsResult};
use crate::nls::loader::NlsLoader;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Guid {
    pub data: [u8; 16],
}

impl Guid {
    pub fn from_le_bytes(data: [u8; 16]) -> Self {
        Self { data }
    }
}

#[derive(Clone, Debug)]
pub struct SortGuid {
    pub id: Guid,
    pub flags: u32,
    pub compr: u32,
    pub except: u32,
    pub ling_except: u32,
    pub casemap: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct SortCompression {
    pub offset: u32,
    pub minchar: u16,
    pub maxchar: u16,
    pub len: [u16; 8],
}

#[derive(Clone, Copy, Debug)]
pub struct JamoSort {
    pub is_old: u8,
    pub leading: u8,
    pub vowel: u8,
    pub trailing: u8,
    pub weight: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharWeights(pub u32);

impl CharWeights {
    pub fn primary(self) -> u8 {
        (self.0 & 0xff) as u8
    }
    pub fn script(self) -> u8 {
        ((self.0 >> 8) & 0xff) as u8
    }
    pub fn diacritic(self) -> u8 {
        ((self.0 >> 16) & 0xff) as u8
    }
    pub fn case(self) -> u8 {
        ((self.0 >> 24) & 0xff) as u8
    }
    pub fn val(self) -> u32 {
        self.0
    }
    pub fn with_case(self, c: u8) -> Self {
        Self((self.0 & 0x00ffffff) | ((c as u32) << 24))
    }
    pub fn with_diacritic(self, d: u8) -> Self {
        Self((self.0 & 0xff00ffff) | ((d as u32) << 16))
    }
}

#[derive(Clone, Debug)]
pub struct SortTable {
    pub keys: Vec<u32>,
    pub casemap: Vec<u16>,
    pub guids: Vec<SortGuid>,
    pub expansions: Vec<[u16; 2]>,
    pub compressions: Vec<SortCompression>,
    pub compr_data: Vec<u16>,
    pub jamo: Vec<JamoSort>,
    pub ctypes: Vec<u16>,
    pub ctype_idx: Vec<u8>,
    pub version: u32,
}

impl SortTable {
    pub fn load(loader: &NlsLoader) -> NlsResult<Arc<Self>> {
        let data = loader.load_sortdefault()?;
        Ok(Arc::new(Self::parse(&data)?))
    }

    pub fn parse(data: &[u8]) -> NlsResult<Self> {
        if data.len() < 16 {
            return Err(NlsError::NlsFileCorrupt("sortdefault.nls too small".into()));
        }

        let sortkeys = read_u32(data, 0x00) as usize;
        let casemaps_off = read_u32(data, 0x04) as usize;
        let ctypes_off = read_u32(data, 0x08) as usize;
        let sortids_off = read_u32(data, 0x0c) as usize;

        if sortkeys + 0x10000 * 4 > casemaps_off || casemaps_off >= ctypes_off || ctypes_off >= sortids_off {
            return Err(NlsError::NlsFileCorrupt("sortdefault.nls invalid offsets".into()));
        }

        let keys: Vec<u32> = (0..0x10000)
            .map(|i| read_u32(data, sortkeys + i * 4))
            .collect();

        let casemap_len = (ctypes_off - casemaps_off) / 2;
        let casemap: Vec<u16> = (0..casemap_len)
            .map(|i| read_u16(data, casemaps_off + i * 2))
            .collect();

        let ctype_idx_size = read_u16(data, ctypes_off + 2) as usize;
        let ctypes_len = (sortids_off - ctypes_off - 4 - ctype_idx_size) / 2;
        let ctypes: Vec<u16> = (0..ctypes_len)
            .map(|i| read_u16(data, ctypes_off + 4 + i * 2))
            .collect();
        let ctype_idx: Vec<u8> = data[ctypes_off + 4 + ctypes_len * 2..ctypes_off + 4 + ctypes_len * 2 + ctype_idx_size].to_vec();

        let mut off = sortids_off;
        let version = read_u32(data, off);
        off += 4;
        let guid_count = read_u32(data, off) as usize;
        off += 4;

        let mut guids = Vec::with_capacity(guid_count);
        for _ in 0..guid_count {
            let mut id = [0u8; 16];
            id.copy_from_slice(&data[off..off + 16]);
            guids.push(SortGuid {
                id: Guid::from_le_bytes(id),
                flags: read_u32(data, off + 16),
                compr: read_u32(data, off + 20),
                except: read_u32(data, off + 24),
                ling_except: read_u32(data, off + 28),
                casemap: read_u32(data, off + 32),
            });
            off += 36;
        }

        let exp_count = read_u32(data, off) as usize;
        off += 4;
        let expansions: Vec<[u16; 2]> = (0..exp_count)
            .map(|i| {
                let eoff = off + i * 4;
                [read_u16(data, eoff), read_u16(data, eoff + 2)]
            })
            .collect();
        off += exp_count * 4;

        let compr_count = read_u32(data, off) as usize;
        off += 4;
        let compressions: Vec<SortCompression> = (0..compr_count)
            .map(|i| {
                let coff = off + i * 24;
                SortCompression {
                    offset: read_u32(data, coff),
                    minchar: read_u16(data, coff + 4),
                    maxchar: read_u16(data, coff + 6),
                    len: [
                        read_u16(data, coff + 8),
                        read_u16(data, coff + 10),
                        read_u16(data, coff + 12),
                        read_u16(data, coff + 14),
                        read_u16(data, coff + 16),
                        read_u16(data, coff + 18),
                        read_u16(data, coff + 20),
                        read_u16(data, coff + 22),
                    ],
                }
            })
            .collect();

        let compr_data_off = off;
        let jamo_count_off = compr_data_off;
        let jamo_count = read_u32(data, jamo_count_off) as usize;
        let jamo_off = jamo_count_off + 4;
        let jamo: Vec<JamoSort> = (0..jamo_count)
            .map(|i| {
                let joff = jamo_off + i * 8;
                JamoSort {
                    is_old: data[joff],
                    leading: data[joff + 1],
                    vowel: data[joff + 2],
                    trailing: data[joff + 3],
                    weight: data[joff + 4],
                }
            })
            .collect();

        let compr_data_len = (jamo_off - compr_data_off) / 2;
        let compr_data: Vec<u16> = (0..compr_data_len)
            .map(|i| read_u16(data, compr_data_off + i * 2))
            .collect();

        Ok(Self {
            keys,
            casemap,
            guids,
            expansions,
            compressions,
            compr_data,
            jamo,
            ctypes,
            ctype_idx,
            version,
        })
    }

    pub fn find_sortguid(&self, id: &Guid) -> Option<&SortGuid> {
        self.guids.iter().find(|g| g.id == *id)
    }

    pub fn default_guid(&self) -> Option<&SortGuid> {
        self.guids.first()
    }

    pub fn get_char_weights(&self, ch: u16, except: u32) -> CharWeights {
        let val = if except != 0 {
            let hi = self.keys[except as usize + (ch >> 8) as usize];
            self.keys[hi as usize + (ch & 0xff) as usize]
        } else {
            *self.keys.get(ch as usize).unwrap_or(&0)
        };
        CharWeights(val)
    }

    pub fn get_char_type(&self, level: u8, ch: u16) -> u16 {
        if self.ctypes.is_empty() || self.ctype_idx.is_empty() {
            return 0;
        }
        let idx = self.ctype_idx.get(ch as usize).copied().unwrap_or(0) as usize;
        if idx >= self.ctypes.len() {
            return 0;
        }
        let base = self.ctypes[idx] as usize;
        match level {
            1 => self.ctypes.get(base).copied().unwrap_or(0),
            2 => self.ctypes.get(base + 1).copied().unwrap_or(0),
            3 => self.ctypes.get(base + 2).copied().unwrap_or(0),
            _ => 0,
        }
    }
}

fn read_u16(data: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([data[off], data[off + 1]])
}

fn read_u32(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

pub fn compare_string_ordinal(str1: &[u16], str2: &[u16], case_insensitive: bool) -> i32 {
    use crate::types::{CSTR_EQUAL, CSTR_GREATER_THAN, CSTR_LESS_THAN};
    let len = str1.len().max(str2.len());
    for i in 0..len {
        let mut c1 = str1.get(i).copied().unwrap_or(0);
        let mut c2 = str2.get(i).copied().unwrap_or(0);
        if case_insensitive {
            if c1 >= b'A' as u16 && c1 <= b'Z' as u16 {
                c1 += b'a' as u16 - b'A' as u16;
            }
            if c2 >= b'A' as u16 && c2 <= b'Z' as u16 {
                c2 += b'a' as u16 - b'A' as u16;
            }
        }
        if c1 < c2 {
            return CSTR_LESS_THAN;
        }
        if c1 > c2 {
            return CSTR_GREATER_THAN;
        }
    }
    if str1.len() < str2.len() {
        CSTR_LESS_THAN
    } else if str1.len() > str2.len() {
        CSTR_GREATER_THAN
    } else {
        CSTR_EQUAL
    }
}
