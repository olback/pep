use crate::{error::PeResult, Characteristics, MachineType};

#[derive(Debug)]
pub struct CoffHeader {
    /// PE Signature ("PE\0\0")
    pub signature: u32,
    /// Machine type
    pub machine: MachineType,
    /// Number of sections
    pub number_of_sections: u16,
    /// Time and date stamp (unix timestamp)
    pub time_date_stamp: u32,
    /// File pointer to symbol table
    pub pointer_to_symbol_table: u32,
    /// Number of symbols
    pub number_of_symbols: u32,
    /// Size of optional header
    pub size_of_optional_header: u16,
    /// Characteristics
    pub characteristics: Characteristics,
}

impl CoffHeader {
    pub const FILE_SIZE: usize = 24;

    pub fn parse(data: &[u8; Self::FILE_SIZE]) -> PeResult<CoffHeader> {
        let signature = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        if signature == u32::from_le_bytes([b'P', b'E', 0, 0]) {
            Ok(Self {
                signature,
                machine: MachineType::try_from(u16::from_le_bytes([data[4], data[5]]))?,
                number_of_sections: u16::from_le_bytes([data[6], data[7]]),
                time_date_stamp: u32::from_le_bytes([data[8], data[9], data[10], data[11]]),
                pointer_to_symbol_table: u32::from_le_bytes([
                    data[12], data[13], data[14], data[15],
                ]),
                number_of_symbols: u32::from_le_bytes([data[16], data[17], data[18], data[19]]),
                size_of_optional_header: u16::from_le_bytes([data[20], data[21]]),
                characteristics: Characteristics::new(u16::from_le_bytes([data[22], data[23]])),
            })
        } else {
            Err(crate::error::Error::InvalidCoffSignature)
        }
    }
}
