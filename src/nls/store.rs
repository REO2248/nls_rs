
use std::collections::HashMap;
use std::path::Path;
#[cfg(feature = "fs")]
use std::path::PathBuf;
use std::sync::Arc;

use crate::error::{NlsError, NlsResult};

pub type NlsBytes = Arc<Vec<u8>>;

#[derive(Clone)]
pub enum NlsStore {
    #[cfg(feature = "fs")]
    Fs { base_dir: PathBuf },
    Memory { files: Arc<HashMap<String, NlsBytes>> },
}

impl NlsStore {
    pub fn from_dir(dir: impl AsRef<Path>) -> Self {
        #[cfg(feature = "fs")]
        {
            Self::Fs {
                base_dir: dir.as_ref().to_path_buf(),
            }
        }
        #[cfg(not(feature = "fs"))]
        {
            let _ = dir.as_ref();
            panic!("NlsStore::from_dir requires the `fs` feature");
        }
    }

    pub fn memory(files: HashMap<String, Vec<u8>>) -> Self {
        let mapped = files
            .into_iter()
            .map(|(k, v)| (k, Arc::new(v)))
            .collect();
        Self::Memory { files: Arc::new(mapped) }
    }

    pub fn with_file(mut self, name: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        match &mut self {
            Self::Memory { files } => {
                let mut map = HashMap::clone(files);
                map.insert(name.into(), Arc::new(data.into()));
                Self::Memory {
                    files: Arc::new(map),
                }
            }
            #[cfg(feature = "fs")]
            Self::Fs { .. } => self,
        }
    }

    pub fn get(&self, name: &str) -> NlsResult<NlsBytes> {
        match self {
            #[cfg(feature = "fs")]
            Self::Fs { base_dir } => {
                use std::fs;
                let path = base_dir.join(name);
                let data = fs::read(&path).map_err(|_| {
                    NlsError::NlsFileNotFound(path.display().to_string())
                })?;
                Ok(Arc::new(data))
            }
            Self::Memory { files } => files
                .get(name)
                .cloned()
                .ok_or_else(|| NlsError::NlsFileNotFound(name.to_string())),
        }
    }
}
