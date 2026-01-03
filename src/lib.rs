#![no_std]

mod characteristics;
mod coff_header;
mod coff_optional_header;
mod dll_characteristics;
mod dos_header;
mod error;
mod image_subsystem;
mod machine_type;
mod magic;
mod section_header;
mod utils;

pub(crate) use utils::BitFlags;

pub use {
    characteristics::Characteristics,
    coff_header::CoffHeader,
    coff_optional_header::CoffOptionalHeader,
    dll_characteristics::DllCharacteristics,
    dos_header::DosHeader,
    error::{Error, PeResult},
    image_subsystem::ImageSubsystem,
    machine_type::MachineType,
    magic::Magic,
    section_header::{SectionHeader, SectionHeaderFlags, SectionHeaderIterator},
};

pub struct PeFile<'a> {
    data: &'a [u8],
    dos_header: DosHeader,
    coff_header: CoffHeader,
    optional_header: Option<CoffOptionalHeader>,
}

impl core::fmt::Debug for PeFile<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PeFile")
            .field("data", &format_args!("[u8; {}]", self.data.len()))
            .field("dos_header", &self.dos_header)
            .field("coff_header", &self.coff_header)
            .field("optional_header", &self.optional_header)
            .finish()
    }
}

impl<'a> PeFile<'a> {
    pub fn new(data: &'a [u8]) -> PeResult<PeFile<'a>> {
        let dos_header_data = data
            .get(0..DosHeader::FILE_SIZE)
            .ok_or(Error::NotEnoughData)?
            .try_into()
            .map_err(|_| Error::InvalidDataFrameSize)?;
        let dos_header = DosHeader::parse(dos_header_data)?;

        let coff_header_data = data
            .get(dos_header.lfanew as usize..(dos_header.lfanew as usize + CoffHeader::FILE_SIZE))
            .ok_or(Error::NotEnoughData)?
            .try_into()
            .map_err(|_| Error::InvalidDataFrameSize)?;
        let coff_header = CoffHeader::parse(coff_header_data)?;

        let opt_start = dos_header.lfanew as usize + CoffHeader::FILE_SIZE;
        let opt_end = opt_start + coff_header.size_of_optional_header as usize;
        let opt_data = data.get(opt_start..opt_end).ok_or(Error::NotEnoughData)?;
        let optional_header = CoffOptionalHeader::parse(opt_data)?;

        Ok(Self {
            data,
            dos_header,
            coff_header,
            optional_header,
        })
    }

    pub fn dos_header(&self) -> &DosHeader {
        &self.dos_header
    }

    pub fn dos_stub(&self) -> &'a [u8] {
        &self.data[DosHeader::FILE_SIZE..self.dos_header.lfanew as usize]
    }

    pub fn coff_header(&self) -> &CoffHeader {
        &self.coff_header
    }

    pub fn optional_header(&self) -> Option<&CoffOptionalHeader> {
        self.optional_header.as_ref()
    }

    pub fn section_header(&self, index: usize) -> PeResult<SectionHeader> {
        let byets = self.section_header_bytes(index)?;
        SectionHeader::parse(byets)
    }

    pub fn section_header_bytes(
        &self,
        index: usize,
    ) -> PeResult<&'a [u8; SectionHeader::FILE_SIZE]> {
        if index >= self.coff_header.number_of_sections as usize {
            return Err(Error::SectionIndexOutOfBounds(index));
        }

        let section_header_table_start = self.section_header_table_start();
        let section_size = SectionHeader::FILE_SIZE;
        let start = section_header_table_start + index * section_size;
        let end = start + section_size;

        self.data
            .get(start..end)
            .ok_or(Error::SectionIndexOutOfBounds(index))?
            .try_into()
            .map_err(|_| Error::SectionIndexOutOfBounds(index))
    }

    pub fn sections_iter(&'a self) -> SectionHeaderIterator<'a> {
        SectionHeaderIterator {
            pe_file: self,
            current_index: 0,
        }
    }

    // Should this return an Option<usize> instead? What if the section_header_table_start is out of bounds?
    fn section_header_table_start(&self) -> usize {
        self.dos_header.lfanew as usize
            + CoffHeader::FILE_SIZE
            + self.coff_header.size_of_optional_header as usize
    }
}
