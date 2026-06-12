use crate::context::NlsContext;

pub fn get_acp(_ctx: &NlsContext) -> u32 {
    1252
}

pub fn get_oem_cp(_ctx: &NlsContext) -> u32 {
    437
}

pub fn is_valid_codepage(_ctx: &NlsContext, _codepage: u32) -> bool {
    true
}

pub fn locale_name_to_lcid(_ctx: &NlsContext, _name: &str) -> Option<u32> {
    Some(1033)
}
