use crate::{
    error::{Error, PeResult},
    CoffOptionalHeader, Magic,
};

#[derive(Debug, Clone, Copy)]
pub struct CoffStandardFields {
    pub magic: Magic,
    pub major_linker_version: u8,
    pub minor_linker_version: u8,
    pub size_of_code: u32,
    pub size_of_initialized_data: u32,
    pub size_of_uninitialized_data: u32,
    pub address_of_entry_point: u32,
    pub base_of_code: u32,
    /// Only present in PE32 format
    pub base_of_data: Option<u32>,
}

impl CoffStandardFields {
    pub const FILE_SIZE_PE: usize = 28;
    pub const FILE_SIZE_PE_PLUS: usize = 24;

    pub fn parse_pe(
        data: &[u8; CoffOptionalHeader::TOTAL_OPT_PE_SIZE],
    ) -> PeResult<CoffStandardFields> {
        let magic = Magic::try_from(u16::from_le_bytes([data[0], data[1]]))?;

        if magic != Magic::Pe32 {
            return Err(Error::InvalidPeFile);
        }

        Ok(CoffStandardFields {
            magic,
            major_linker_version: data[2],
            minor_linker_version: data[3],
            size_of_code: u32::from_le_bytes([data[4], data[5], data[6], data[7]]),
            size_of_initialized_data: u32::from_le_bytes([data[8], data[9], data[10], data[11]]),
            size_of_uninitialized_data: u32::from_le_bytes([
                data[12], data[13], data[14], data[15],
            ]),
            address_of_entry_point: u32::from_le_bytes([data[16], data[17], data[18], data[19]]),
            base_of_code: u32::from_le_bytes([data[20], data[21], data[22], data[23]]),
            base_of_data: Some(u32::from_le_bytes([data[24], data[25], data[26], data[27]])),
        })
    }

    pub fn parse_pe_plus(
        data: &[u8; CoffOptionalHeader::TOTAL_OPT_PE_PLUS_SIZE],
    ) -> PeResult<CoffStandardFields> {
        let magic = Magic::try_from(u16::from_le_bytes([data[0], data[1]]))?;

        if magic != Magic::Pe32Plus {
            return Err(Error::InvalidPeFile);
        }

        Ok(CoffStandardFields {
            magic,
            major_linker_version: data[2],
            minor_linker_version: data[3],
            size_of_code: u32::from_le_bytes([data[4], data[5], data[6], data[7]]),
            size_of_initialized_data: u32::from_le_bytes([data[8], data[9], data[10], data[11]]),
            size_of_uninitialized_data: u32::from_le_bytes([
                data[12], data[13], data[14], data[15],
            ]),
            address_of_entry_point: u32::from_le_bytes([data[16], data[17], data[18], data[19]]),
            base_of_code: u32::from_le_bytes([data[20], data[21], data[22], data[23]]),
            base_of_data: None,
        })
    }
}
