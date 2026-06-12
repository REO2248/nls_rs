use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum NtStatus {
    Success = 0,
    BufferTooSmall = 0xC0000023u32 as i32,
    SomeNotMapped = 0x00000107,
    NoUnicodeTranslation = 0xC0000320u32 as i32,
    InvalidParameter = 0xC000000Du32 as i32,
    NoMemory = 0xC0000017u32 as i32,
    ObjectNameNotFound = 0xC0000034u32 as i32,
}

impl NtStatus {
    pub fn is_success(self) -> bool {
        self as i32 >= 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum WinError {
    Success = 0,
    InvalidParameter = 87,
    InvalidFlags = 1004,
    NoUnicodeTranslation = 1113,
    InsufficientBuffer = 122,
    NotEnoughMemory = 8,
}

impl WinError {
    pub fn from_ntstatus(status: NtStatus) -> Self {
        match status {
            NtStatus::Success => WinError::Success,
            NtStatus::BufferTooSmall => WinError::InsufficientBuffer,
            NtStatus::SomeNotMapped => WinError::Success,
            NtStatus::NoUnicodeTranslation => WinError::NoUnicodeTranslation,
            NtStatus::InvalidParameter => WinError::InvalidParameter,
            NtStatus::NoMemory => WinError::NotEnoughMemory,
            NtStatus::ObjectNameNotFound => WinError::InvalidParameter,
        }
    }
}

#[derive(Debug, Error)]
pub enum NlsError {
    #[error("invalid code page: {0}")]
    InvalidCodePage(u32),

    #[error("invalid flags: {0:#x}")]
    InvalidFlags(u32),

    #[error("no unicode translation")]
    NoUnicodeTranslation,

    #[error("insufficient buffer: need {needed}, got {got}")]
    InsufficientBuffer { needed: usize, got: usize },

    #[error("invalid parameter")]
    InvalidParameter,

    #[error("nls file not found: {0}")]
    NlsFileNotFound(String),

    #[error("nls file corrupt: {0}")]
    NlsFileCorrupt(String),

    #[error("some characters not mapped")]
    SomeNotMapped,

    #[error("not enough memory")]
    NoMemory,

    #[error("locale not found")]
    LocaleNotFound,

    #[error("object name not found")]
    ObjectNameNotFound,

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl NlsError {
    pub fn win_error(&self) -> WinError {
        match self {
            NlsError::InvalidCodePage(_) | NlsError::InvalidParameter | NlsError::LocaleNotFound => {
                WinError::InvalidParameter
            }
            NlsError::InvalidFlags(_) => WinError::InvalidFlags,
            NlsError::NoUnicodeTranslation => WinError::NoUnicodeTranslation,
            NlsError::InsufficientBuffer { .. } => WinError::InsufficientBuffer,
            NlsError::NoMemory => WinError::NotEnoughMemory,
            _ => WinError::InvalidParameter,
        }
    }
}

pub type NlsResult<T> = Result<T, NlsError>;
