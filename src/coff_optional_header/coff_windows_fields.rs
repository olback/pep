use crate::{
    error::{Error, PeResult},
    CoffOptionalHeader, DllCharacteristics, ImageSubsystem,
};

#[derive(Debug, Clone, Copy)]
pub struct CoffWindowsFields {
    pub image_base: u64, // Changed to u64 to accommodate PE32+ format
    pub section_alignment: u32,
    pub file_alignment: u32,
    pub major_operating_system_version: u16,
    pub minor_operating_system_version: u16,
    pub major_image_version: u16,
    pub minor_image_version: u16,
    pub major_subsystem_version: u16,
    pub minor_subsystem_version: u16,
    pub win32_version_value: u32,
    pub size_of_image: u32,
    pub size_of_headers: u32,
    pub check_sum: u32,
    pub subsystem: ImageSubsystem,
    pub dll_characteristics: DllCharacteristics,
    pub size_of_stack_reserve: u64,
    pub size_of_stack_commit: u64,
    pub size_of_heap_reserve: u64,
    pub size_of_heap_commit: u64,
    pub loader_flags: u32,
    pub number_of_rva_and_sizes: u32,
}

impl CoffWindowsFields {
    pub const OFFSET_PE: usize = 28;
    pub const OFFSET_PE_PLUS: usize = 24;
    pub const FILE_SIZE_PE: usize = 68;
    pub const FILE_SIZE_PE_PLUS: usize = 88;

    pub fn parse_pe(
        data: &[u8; CoffOptionalHeader::TOTAL_OPT_PE_SIZE],
    ) -> PeResult<CoffWindowsFields> {
        Ok(Self {
            image_base: u32::from_le_bytes([data[28], data[29], data[30], data[31]]) as u64,
            section_alignment: u32::from_le_bytes([data[32], data[33], data[34], data[35]]),
            file_alignment: u32::from_le_bytes([data[36], data[37], data[38], data[39]]),
            major_operating_system_version: u16::from_le_bytes([data[40], data[41]]),
            minor_operating_system_version: u16::from_le_bytes([data[42], data[43]]),
            major_image_version: u16::from_le_bytes([data[44], data[45]]),
            minor_image_version: u16::from_le_bytes([data[46], data[47]]),
            major_subsystem_version: u16::from_le_bytes([data[48], data[49]]),
            minor_subsystem_version: u16::from_le_bytes([data[50], data[51]]),
            win32_version_value: u32::from_le_bytes([data[52], data[53], data[54], data[55]]),
            size_of_image: u32::from_le_bytes([data[56], data[57], data[58], data[59]]),
            size_of_headers: u32::from_le_bytes([data[60], data[61], data[62], data[63]]),
            check_sum: u32::from_le_bytes([data[64], data[65], data[66], data[67]]),
            subsystem: ImageSubsystem::try_from(u16::from_le_bytes([data[68], data[69]]))?,
            dll_characteristics: DllCharacteristics::new(u16::from_le_bytes([data[70], data[71]])),
            size_of_stack_reserve: u32::from_le_bytes([data[72], data[73], data[74], data[75]])
                as u64,
            size_of_stack_commit: u32::from_le_bytes([data[76], data[77], data[78], data[79]])
                as u64,
            size_of_heap_reserve: u32::from_le_bytes([data[80], data[81], data[82], data[83]])
                as u64,
            size_of_heap_commit: u32::from_le_bytes([data[84], data[85], data[86], data[87]])
                as u64,
            loader_flags: u32::from_le_bytes([data[88], data[89], data[90], data[91]]),
            number_of_rva_and_sizes: u32::from_le_bytes([data[92], data[93], data[94], data[95]]),
        })
    }

    pub fn parse_pe_plus(
        data: &[u8; CoffOptionalHeader::TOTAL_OPT_PE_PLUS_SIZE],
    ) -> PeResult<CoffWindowsFields> {
        Ok(Self {
            image_base: u64::from_le_bytes([
                data[24], data[25], data[26], data[27], data[28], data[29], data[30], data[31],
            ]),
            section_alignment: u32::from_le_bytes([data[32], data[33], data[34], data[35]]),
            file_alignment: u32::from_le_bytes([data[36], data[37], data[38], data[39]]),
            major_operating_system_version: u16::from_le_bytes([data[40], data[41]]),
            minor_operating_system_version: u16::from_le_bytes([data[42], data[43]]),
            major_image_version: u16::from_le_bytes([data[44], data[45]]),
            minor_image_version: u16::from_le_bytes([data[46], data[47]]),
            major_subsystem_version: u16::from_le_bytes([data[48], data[49]]),
            minor_subsystem_version: u16::from_le_bytes([data[50], data[51]]),
            win32_version_value: u32::from_le_bytes([data[52], data[53], data[54], data[55]]),
            size_of_image: u32::from_le_bytes([data[56], data[57], data[58], data[59]]),
            size_of_headers: u32::from_le_bytes([data[60], data[61], data[62], data[63]]),
            check_sum: u32::from_le_bytes([data[64], data[65], data[66], data[67]]),
            subsystem: ImageSubsystem::try_from(u16::from_le_bytes([data[68], data[69]]))?,
            dll_characteristics: DllCharacteristics::new(u16::from_le_bytes([data[70], data[71]])),
            size_of_stack_reserve: u64::from_le_bytes([
                data[72], data[73], data[74], data[75], data[76], data[77], data[78], data[79],
            ]),
            size_of_stack_commit: u64::from_le_bytes([
                data[80], data[81], data[82], data[83], data[84], data[85], data[86], data[87],
            ]),
            size_of_heap_reserve: u64::from_le_bytes([
                data[88], data[89], data[90], data[91], data[92], data[93], data[94], data[95],
            ]),
            size_of_heap_commit: u64::from_le_bytes([
                data[96], data[97], data[98], data[99], data[100], data[101], data[102], data[103],
            ]),
            loader_flags: u32::from_le_bytes([data[104], data[105], data[106], data[107]]),
            number_of_rva_and_sizes: u32::from_le_bytes([
                data[108], data[109], data[110], data[111],
            ]),
        })
    }
}
