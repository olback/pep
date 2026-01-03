use super::DataDirectory;
use crate::{error::PeResult, CoffOptionalHeader};

#[derive(Debug, Clone, Copy)]
pub struct CoffDataDirectories {
    pub export_table: DataDirectory,
    pub import_table: DataDirectory,
    pub resource_table: DataDirectory,
    pub exception_table: DataDirectory,
    pub certificate_table: DataDirectory,
    pub base_relocation_table: DataDirectory,
    pub debug: DataDirectory,
    pub architecture: DataDirectory,
    pub global_ptr: DataDirectory,
    pub tls_table: DataDirectory,
    pub load_config_table: DataDirectory,
    pub bound_import: DataDirectory,
    pub iat: DataDirectory,
    pub delay_import_descriptor: DataDirectory,
    pub clr_runtime_header: DataDirectory,
    reserved: DataDirectory,
}

impl CoffDataDirectories {
    pub const OFFSET_PE: usize = 96;
    pub const OFFSET_PE_PLUS: usize = 112;
    pub const FILE_SIZE: usize = 128;

    pub fn parse<const SZ: usize, const OFFSET: usize>(
        data: &[u8; SZ],
    ) -> PeResult<CoffDataDirectories> {
        let s = CoffDataDirectories {
            export_table: DataDirectory::parse(
                data.get(OFFSET..OFFSET + 8)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            import_table: DataDirectory::parse(
                data.get(OFFSET + 8..OFFSET + 16)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            resource_table: DataDirectory::parse(
                data.get(OFFSET + 16..OFFSET + 24)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            exception_table: DataDirectory::parse(
                data.get(OFFSET + 24..OFFSET + 32)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            certificate_table: DataDirectory::parse(
                data.get(OFFSET + 32..OFFSET + 40)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            base_relocation_table: DataDirectory::parse(
                data.get(OFFSET + 40..OFFSET + 48)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            debug: DataDirectory::parse(
                data.get(OFFSET + 48..OFFSET + 56)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            architecture: DataDirectory::parse(
                data.get(OFFSET + 56..OFFSET + 64)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            global_ptr: DataDirectory::parse(
                data.get(OFFSET + 64..OFFSET + 72)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            tls_table: DataDirectory::parse(
                data.get(OFFSET + 72..OFFSET + 80)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            load_config_table: DataDirectory::parse(
                data.get(OFFSET + 80..OFFSET + 88)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            bound_import: DataDirectory::parse(
                data.get(OFFSET + 88..OFFSET + 96)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            iat: DataDirectory::parse(
                data.get(OFFSET + 96..OFFSET + 104)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            delay_import_descriptor: DataDirectory::parse(
                data.get(OFFSET + 104..OFFSET + 112)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            clr_runtime_header: DataDirectory::parse(
                data.get(OFFSET + 112..OFFSET + 120)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
            reserved: DataDirectory::parse(
                data.get(OFFSET + 120..OFFSET + 128)
                    .ok_or(crate::error::Error::NotEnoughData)?
                    .try_into()
                    .map_err(|_| crate::error::Error::InvalidDataFrameSize)?,
            )?,
        };

        if s.reserved.size != 0 || s.reserved.virtual_address != 0 {
            return Err(crate::error::Error::InvalidPeFile);
        }

        Ok(s)
    }

    pub fn parse_pe(
        data: &[u8; CoffOptionalHeader::TOTAL_OPT_PE_SIZE],
    ) -> PeResult<CoffDataDirectories> {
        Self::parse::<_, { Self::OFFSET_PE }>(data)
    }

    pub fn parse_pe_plus(
        data: &[u8; CoffOptionalHeader::TOTAL_OPT_PE_PLUS_SIZE],
    ) -> PeResult<CoffDataDirectories> {
        Self::parse::<_, { Self::OFFSET_PE_PLUS }>(data)
    }
}
