use crate::error::PeResult;

mod coff_data_directories;
mod coff_standard_fields;
mod coff_windows_fields;
mod data_directory;

pub use {
    coff_data_directories::CoffDataDirectories, coff_standard_fields::CoffStandardFields,
    coff_windows_fields::CoffWindowsFields, data_directory::DataDirectory,
};

#[derive(Debug, Clone, Copy)]
pub struct CoffOptionalHeader {
    pub standard_fields: CoffStandardFields,
    pub windows_fields: CoffWindowsFields,
    pub data_directories: CoffDataDirectories,
}

impl CoffOptionalHeader {
    pub const TOTAL_OPT_PE_SIZE: usize = CoffStandardFields::FILE_SIZE_PE
        + CoffWindowsFields::FILE_SIZE_PE
        + CoffDataDirectories::FILE_SIZE;
    pub const TOTAL_OPT_PE_PLUS_SIZE: usize = CoffStandardFields::FILE_SIZE_PE_PLUS
        + CoffWindowsFields::FILE_SIZE_PE_PLUS
        + CoffDataDirectories::FILE_SIZE;

    pub fn parse(data: &[u8]) -> PeResult<Option<CoffOptionalHeader>> {
        match data.len() {
            0 => Ok(None),
            Self::TOTAL_OPT_PE_SIZE => {
                let sized_data = data
                    .try_into()
                    .map_err(|_| crate::Error::InvalidDataFrameSize)?;
                let standard_fields = CoffStandardFields::parse_pe(sized_data)?;
                let windows_fields = CoffWindowsFields::parse_pe(sized_data)?;
                let data_directories = CoffDataDirectories::parse_pe(sized_data)?;
                Ok(Some(CoffOptionalHeader {
                    standard_fields,
                    windows_fields,
                    data_directories,
                }))
            }
            Self::TOTAL_OPT_PE_PLUS_SIZE => {
                let sized_data = data
                    .try_into()
                    .map_err(|_| crate::Error::InvalidDataFrameSize)?;
                let standard_fields = CoffStandardFields::parse_pe_plus(sized_data)?;
                let windows_fields = CoffWindowsFields::parse_pe_plus(sized_data)?;
                let data_directories = CoffDataDirectories::parse_pe_plus(sized_data)?;
                Ok(Some(CoffOptionalHeader {
                    standard_fields,
                    windows_fields,
                    data_directories,
                }))
            }
            _ => Err(crate::Error::InvalidPeFile),
        }
    }
}
