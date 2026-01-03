use crate::{Error, PeResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataDirectory {
    pub virtual_address: u32,
    pub size: u32,
}

impl DataDirectory {
    pub const FILE_SIZE: usize = 8;

    pub fn parse(data: &[u8; 8]) -> PeResult<Self> {
        let virtual_address = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let size = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);

        Ok(DataDirectory {
            virtual_address,
            size,
        })
    }
}
