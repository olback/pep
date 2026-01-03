use crate::PeResult;

mod section_header_flags;
mod section_header_iterator;

pub use {
    section_header_flags::SectionHeaderFlags, section_header_iterator::SectionHeaderIterator,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SectionHeader {
    pub name: [u8; 8],
    pub virtual_size: u32,
    pub virtual_address: u32,
    pub size_of_raw_data: u32,
    pub pointer_to_raw_data: u32,
    pub pointer_to_relocations: u32,
    pub pointer_to_linenumbers: u32,
    pub number_of_relocations: u16,
    pub number_of_linenumbers: u16,
    pub characteristics: SectionHeaderFlags,
}

impl SectionHeader {
    pub const FILE_SIZE: usize = 40;

    pub fn parse(data: &[u8; Self::FILE_SIZE]) -> PeResult<Self> {
        Ok(SectionHeader {
            name: [
                data[0], data[1], data[2], data[3], data[4], data[5], data[6], data[7],
            ],
            virtual_size: u32::from_le_bytes([data[8], data[9], data[10], data[11]]),
            virtual_address: u32::from_le_bytes([data[12], data[13], data[14], data[15]]),
            size_of_raw_data: u32::from_le_bytes([data[16], data[17], data[18], data[19]]),
            pointer_to_raw_data: u32::from_le_bytes([data[20], data[21], data[22], data[23]]),
            pointer_to_relocations: u32::from_le_bytes([data[24], data[25], data[26], data[27]]),
            pointer_to_linenumbers: u32::from_le_bytes([data[28], data[29], data[30], data[31]]),
            number_of_relocations: u16::from_le_bytes([data[32], data[33]]),
            number_of_linenumbers: u16::from_le_bytes([data[34], data[35]]),
            characteristics: SectionHeaderFlags::new(u32::from_le_bytes([
                data[36], data[37], data[38], data[39],
            ])),
        })
    }

    pub fn name_as_str(&self) -> Option<&str> {
        let end = self
            .name
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(self.name.len());
        core::str::from_utf8(&self.name[..end]).ok()
    }
}

impl core::fmt::Debug for SectionHeader {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.name_as_str() {
            Some(name_str) => f
                .debug_struct("SectionHeader")
                .field("name", &name_str)
                .field("virtual_size", &self.virtual_size)
                .field("virtual_address", &self.virtual_address)
                .field("size_of_raw_data", &self.size_of_raw_data)
                .field("pointer_to_raw_data", &self.pointer_to_raw_data)
                .field("pointer_to_relocations", &self.pointer_to_relocations)
                .field("pointer_to_linenumbers", &self.pointer_to_linenumbers)
                .field("number_of_relocations", &self.number_of_relocations)
                .field("number_of_linenumbers", &self.number_of_linenumbers)
                .field("characteristics", &self.characteristics)
                .finish(),
            None => f
                .debug_struct("SectionHeader")
                .field("name", &self.name)
                .field("virtual_size", &self.virtual_size)
                .field("virtual_address", &self.virtual_address)
                .field("size_of_raw_data", &self.size_of_raw_data)
                .field("pointer_to_raw_data", &self.pointer_to_raw_data)
                .field("pointer_to_relocations", &self.pointer_to_relocations)
                .field("pointer_to_linenumbers", &self.pointer_to_linenumbers)
                .field("number_of_relocations", &self.number_of_relocations)
                .field("number_of_linenumbers", &self.number_of_linenumbers)
                .field("characteristics", &self.characteristics)
                .finish(),
        }
    }
}
