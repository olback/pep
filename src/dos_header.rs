use crate::error::PeResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DosHeader {
    pub magic: u16,      // Magic number (typically "MZ")
    pub cblp: u16,       // Bytes on last page of file
    pub cp: u16,         // Pages in file
    pub crlc: u16,       // Relocations
    pub cparhdr: u16,    // Size of header in paragraphs
    pub minalloc: u16,   // Minimum extra paragraphs needed
    pub maxalloc: u16,   // Maximum extra paragraphs needed
    pub ss: u16,         // Initial (relative) SS value
    pub sp: u16,         // Initial SP value
    pub csum: u16,       // Checksum
    pub ip: u16,         // Initial IP value
    pub cs: u16,         // Initial (relative) CS value
    pub lfarlc: u16,     // File address of relocation table
    pub ovno: u16,       // Overlay number
    pub res: [u16; 4],   // Reserved words
    pub oemid: u16,      // OEM identifier
    pub oeminfo: u16,    // OEM information
    pub res2: [u16; 10], // Reserved words
    pub lfanew: u32,     // File address of new exe header (PE header offset)
}

impl DosHeader {
    pub const FILE_SIZE: usize = 64;

    pub fn parse(data: &[u8; Self::FILE_SIZE]) -> PeResult<DosHeader> {
        let magic = u16::from_le_bytes([data[0], data[1]]);
        if magic == u16::from_le_bytes([b'M', b'Z']) {
            Ok(Self {
                magic: u16::from_le_bytes([data[0], data[1]]),
                cblp: u16::from_le_bytes([data[2], data[3]]),
                cp: u16::from_le_bytes([data[4], data[5]]),
                crlc: u16::from_le_bytes([data[6], data[7]]),
                cparhdr: u16::from_le_bytes([data[8], data[9]]),
                minalloc: u16::from_le_bytes([data[10], data[11]]),
                maxalloc: u16::from_le_bytes([data[12], data[13]]),
                ss: u16::from_le_bytes([data[14], data[15]]),
                sp: u16::from_le_bytes([data[16], data[17]]),
                csum: u16::from_le_bytes([data[18], data[19]]),
                ip: u16::from_le_bytes([data[20], data[21]]),
                cs: u16::from_le_bytes([data[22], data[23]]),
                lfarlc: u16::from_le_bytes([data[24], data[25]]),
                ovno: u16::from_le_bytes([data[26], data[27]]),
                res: [
                    u16::from_le_bytes([data[28], data[29]]),
                    u16::from_le_bytes([data[30], data[31]]),
                    u16::from_le_bytes([data[32], data[33]]),
                    u16::from_le_bytes([data[34], data[35]]),
                ],
                oemid: u16::from_le_bytes([data[36], data[37]]),
                oeminfo: u16::from_le_bytes([data[38], data[39]]),
                res2: [
                    u16::from_le_bytes([data[40], data[41]]),
                    u16::from_le_bytes([data[42], data[43]]),
                    u16::from_le_bytes([data[44], data[45]]),
                    u16::from_le_bytes([data[46], data[47]]),
                    u16::from_le_bytes([data[48], data[49]]),
                    u16::from_le_bytes([data[50], data[51]]),
                    u16::from_le_bytes([data[52], data[53]]),
                    u16::from_le_bytes([data[54], data[55]]),
                    u16::from_le_bytes([data[56], data[57]]),
                    u16::from_le_bytes([data[58], data[59]]),
                ],
                lfanew: u32::from_le_bytes([data[60], data[61], data[62], data[63]]),
            })
        } else {
            Err(crate::error::Error::InvalidDosSignature)
        }
    }
}
