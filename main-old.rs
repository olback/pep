// Standard DOS Header constants
const DOS_HEADER_SIGNATURE: u16 = 0x5A4D; // 'MZ'
const DOS_HEADER_SIZE: usize = 0x40;
const DOS_HEADER_PE_ADDRESS_OFFSET: usize = 0x3C;

// Sizes
const COFF_HEADER_SIZE: usize = 0x0018;
// const COFF_HEADER_STANDARD_FIELDS_SIZE: usize = 0x0034 - COFF_HEADER_SIZE;
// const COFF_HEADER_WINDOWS_SIZE: usize =
//     0x0078 - COFF_HEADER_STANDARD_FIELDS_SIZE - COFF_HEADER_SIZE;
const SECTION_SIZE: usize = 8 * 5; // 40 bytes

// Standard PE Header constants
const PE_HEADER_SIGNATURE: u32 = 0x00004550; // 'PE\0\0'
const PE_HEADER_MACHINE_OFFSET: usize = 0x0004;
const PE_HEAFER_NUMBER_OF_SECTIONS_OFFSET: usize = 0x0006;
const PE_HEADER_TIME_DATE_STAMP_OFFSET: usize = 0x0008;
const PE_HEADER_POINTER_TO_SYMBOL_TABLE_OFFSET: usize = 0x0C;
const PE_HEADER_NUMBER_OF_SYMBOLS_OFFSET: usize = 0x0010;
const PE_HEADER_SIZE_OF_OPTIONAL_HEADER_OFFSET: usize = 0x0014;
const PE_HEADER_CHARACTERISTICS_OFFSET: usize = 0x0016;

// Standard COFF Header constants
const PE_HEADER_MAGIC_OFFSET: usize = 0x0018;
const PE_HEADER_MAJOR_LINKER_VERSION_OFFSET: usize = 0x001A;
const PE_HEADER_MINOR_LINKER_VERSION_OFFSET: usize = 0x001B;
const PE_HEADER_SIZE_OF_CODE_OFFSET: usize = 0x001C;
const PE_HEADER_SIZE_OF_INITIALIZED_DATA_OFFSET: usize = 0x0020;
const PE_HEADER_SIZE_OF_UNINITIALIZED_DATA_OFFSET: usize = 0x0024;
const PE_HEADER_ADDRESS_OF_ENTRY_POINT_OFFSET: usize = 0x0028;
const PE_HEADER_BASE_OF_CODE_OFFSET: usize = 0x002C;
const PE_HEADER_BASE_OF_DATA_OFFSET: usize = 0x0030;

// Windows specific fields
const PE_HEADER_IMAGE_BASE_OFFSET: usize = 0x0034;
const PE_HEADER_SECTION_ALIGNMENT_OFFSET: usize = 0x0038;
const PE_HEADER_FILE_ALIGNMENT_OFFSET: usize = 0x003C;
const PE_HEADER_MAJOR_OPERATING_SYSTEM_VERSION_OFFSET: usize = 0x0040;
const PE_HEADER_MINOR_OPERATING_SYSTEM_VERSION_OFFSET: usize = 0x0042;
const PE_HEADER_MAJOR_IMAGE_VERSION_OFFSET: usize = 0x0044;
const PE_HEADER_MINOR_IMAGE_VERSION_OFFSET: usize = 0x0046;
const PE_HEADER_MAJOR_SUBSYSTEM_VERSION_OFFSET: usize = 0x0048;
const PE_HEADER_MINOR_SUBSYSTEM_VERSION_OFFSET: usize = 0x004A;
const PE_HEADER_WIN32_VERSION_VALUE_OFFSET: usize = 0x004C;
const PE_HEADER_SIZE_OF_IMAGE_OFFSET: usize = 0x0050;
const PE_HEADER_SIZE_OF_HEADERS_OFFSET: usize = 0x0054;
const PE_HEADER_CHECKSUM_OFFSET: usize = 0x0058;
const PE_HEADER_SUBSYSTEM_OFFSET: usize = 0x005C;
const PE_HEADER_DLL_CHARACTERISTICS_OFFSET: usize = 0x005E;
const PE_HEADER_SIZE_OF_STACK_RESERVE_OFFSET: usize = 0x0060;
const PE_HEADER_SIZE_OF_STACK_COMMIT_OFFSET: usize = 0x0064;
const PE_HEADER_SIZE_OF_HEAP_RESERVE_OFFSET: usize = 0x0068;
const PE_HEADER_SIZE_OF_HEAP_COMMIT_OFFSET: usize = 0x006C;
const PE_HEADER_LOADER_FLAGS_OFFSET: usize = 0x0070;
const PE_HEADER_NUMBER_OF_RVA_AND_SIZES_OFFSET: usize = 0x0074;

// PE Data Directories
const PE_HEADER_EXPORT_TABLE_OFFSET: usize = 0x0078;
// const PE_HEADER_EXPORT_TABLE_SIZE_OFFSET: usize = 0x007C;
const PE_HEADER_IMPORT_TABLE_OFFSET: usize = 0x0080;
// const PE_HEADER_IMPORT_TABLE_SIZE_OFFSET: usize = 0x0084;
const PE_HEADER_RESOURCE_TABLE_OFFSET: usize = 0x0088;
// const PE_HEADER_RESOURCE_TABLE_SIZE_OFFSET: usize = 0x008C;
const PE_HEADER_EXCEPTION_TABLE_OFFSET: usize = 0x0090;
// const PE_HEADER_EXCEPTION_TABLE_SIZE_OFFSET: usize = 0x0094;
const PE_HEADER_CERTIFICATE_TABLE_OFFSET: usize = 0x0098;
// const PE_HEADER_CERTIFICATE_TABLE_SIZE_OFFSET: usize = 0x009C;
const PE_HEADER_BASE_RELOCATION_TABLE_OFFSET: usize = 0x00A0;
// const PE_HEADER_BASE_RELOCATION_TABLE_SIZE_OFFSET: usize = 0x00A4;
const PE_HEADER_DEBUG_OFFSET: usize = 0x00A8;
// const PE_HEADER_DEBUG_SIZE_OFFSET: usize = 0x00AC;
const PE_HEADER_ARCHITECTURE_DATA_OFFSET: usize = 0x00B0;
// const PE_HEADER_ARCHITECTURE_DATA_DIRECTORYSIZE_OFFSET: usize = 0x00B4;
const PE_HEADER_GLOBAL_PTR_OFFSET: usize = 0x00B8;
// const PE_HEADER_GLOBAL_PTR_SIZE_OFFSET: usize = 0x00BC;
const PE_HEADER_TLS_TABLE_OFFSET: usize = 0x00C0;
// const PE_HEADER_TLS_TABLE_SIZE_OFFSET: usize = 0x00C4;
const PE_HEADER_LOAD_CONFIG_TABLE_OFFSET: usize = 0x00C8;
// const PE_HEADER_LOAD_CONFIG_TABLE_SIZE_OFFSET: usize = 0x00CC;
const PE_HEADER_BOUND_IMPORT_OFFSET: usize = 0x00D0;
// const PE_HEADER_BOUND_IMPORT_SIZE_OFFSET: usize = 0x00D4;
const PE_HEADER_IMPORT_ADDRESS_TABLE_OFFSET: usize = 0x00D8;
// const PE_HEADER_IMPORT_ADDRESS_TABLE_SIZE_OFFSET: usize = 0x00DC;
const PE_HEADER_DELAY_IMPORT_DESCRIPTOR_OFFSET: usize = 0x00E0;
// const PE_HEADER_DELAY_IMPORT_DESCRIPTOR_SIZE_OFFSET: usize = 0x00E4;
const PE_HEADER_CLR_RUNTIME_HEADER_OFFSET: usize = 0x00E8;
// const PE_HEADER_CLR_RUNTIME_HEADER_SIZE_OFFSET: usize = 0x00EC;

fn read_le<T: Sized + Copy + From<u8> + std::ops::Shl<Output = T> + std::ops::BitOr<Output = T>>(
    data: &[u8],
    err: PeFileError,
) -> Result<T, PeFileError> {
    read_le_offset::<T>(data, 0, err)
}

// AI slop
fn read_le_offset<
    T: Sized + Copy + From<u8> + std::ops::Shl<Output = T> + std::ops::BitOr<Output = T>,
>(
    data: &[u8],
    offset: usize,
    err: PeFileError,
) -> Result<T, PeFileError> {
    let size = std::mem::size_of::<T>();
    if offset + size > data.len() {
        return Err(err);
    }

    let mut value = T::from(0u8);
    for i in 0..size {
        value = value | (T::from(data[offset + i]) << T::from((i * 8) as u8));
    }
    Ok(value)
}

struct Rva<'a>(&'a [u8; 8]);

impl<'a> Rva<'a> {
    const SIZE: usize = 8;

    unsafe fn new_unchecked(data: &'a [u8]) -> Self {
        Self(unsafe { &*(data.as_ptr() as *const [u8; 8]) })
    }

    fn new(data: &'a [u8]) -> Result<Self, PeFileError> {
        if data.len() == Self::SIZE {
            Ok(unsafe { Self::new_unchecked(data) })
        } else {
            Err(PeFileError::NotEnoughData)
        }
    }

    fn rva(&self) -> u32 {
        u32::from_le_bytes([self.0[0], self.0[1], self.0[2], self.0[3]])
    }

    fn size(&self) -> u32 {
        u32::from_le_bytes([self.0[4], self.0[5], self.0[6], self.0[7]])
    }
}

struct Section<'a>(&'a [u8; SECTION_SIZE]);

impl<'a> Section<'a> {
    unsafe fn new_unchecked(data: &'a [u8]) -> Self {
        Self(unsafe { &*data.as_ptr().cast::<[u8; SECTION_SIZE]>() })
    }

    fn new(data: &'a [u8]) -> Result<Self, PeFileError> {
        if data.len() == SECTION_SIZE {
            Ok(unsafe { Self::new_unchecked(data) })
        } else {
            Err(PeFileError::NotEnoughData)
        }
    }

    fn name(&self) -> &[u8] {
        &self.0[0..8]
    }

    fn name_str(&self) -> Result<&str, core::str::Utf8Error> {
        let name_bytes = self.name();
        let end = name_bytes
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(name_bytes.len());
        std::str::from_utf8(&name_bytes[..end])
    }

    fn virtual_size(&self) -> u32 {
        u32::from_le_bytes([self.0[8], self.0[9], self.0[10], self.0[11]])
    }

    fn virtual_address(&self) -> u32 {
        u32::from_le_bytes([self.0[12], self.0[13], self.0[14], self.0[15]])
    }

    fn size_of_raw_data(&self) -> u32 {
        u32::from_le_bytes([self.0[16], self.0[17], self.0[18], self.0[19]])
    }

    fn pointer_to_raw_data(&self) -> u32 {
        u32::from_le_bytes([self.0[20], self.0[21], self.0[22], self.0[23]])
    }

    fn pointer_to_relocations(&self) -> u32 {
        u32::from_le_bytes([self.0[24], self.0[25], self.0[26], self.0[27]])
    }

    fn pointer_to_linenumbers(&self) -> u32 {
        u32::from_le_bytes([self.0[28], self.0[29], self.0[30], self.0[31]])
    }

    fn number_of_relocations(&self) -> u16 {
        u16::from_le_bytes([self.0[32], self.0[33]])
    }

    fn number_of_linenumbers(&self) -> u16 {
        u16::from_le_bytes([self.0[34], self.0[35]])
    }

    fn characteristics(&self) -> u32 {
        u32::from_le_bytes([self.0[36], self.0[37], self.0[38], self.0[39]])
    }
}

#[repr(transparent)]
struct PeFile<'a>(&'a [u8]);

impl<'a> PeFile<'a> {
    fn new_unchecked(data: &'a [u8]) -> Self {
        Self(data)
    }

    fn new(data: &'a [u8]) -> Result<Self, PeFileError> {
        let s = Self::new_unchecked(data);
        s.is_valid_pe()?;

        Ok(s)
    }

    fn is_valid_pe(&self) -> Result<bool, PeFileError> {
        self.is_dos_signature_valid()?;
        self.is_pe_signature_valid()?;
        Ok(true)
    }

    fn has_coff_header(&self) -> Result<bool, PeFileError> {
        self.is_pe_signature_valid()?;
        let end = self.pe_header_address()? + PE_HEADER_CHARACTERISTICS_OFFSET + 2;
        // println!("Checking for COFF header, need at least {end:#08x} bytes");
        Ok(self.0.len() >= end)
    }

    fn assert_has_coff_header(&self) -> Result<(), PeFileError> {
        match self.has_coff_header()? {
            true => Ok(()),
            false => Err(PeFileError::InvalidPeHeader),
        }
    }

    fn has_coff_standard_fields(&self) -> Result<bool, PeFileError> {
        let pe_start = self.pe_header_address()?;
        let pe_opt_start = pe_start + COFF_HEADER_SIZE;
        let size_of_optional = self.size_of_optional_header()? as usize;
        let end = pe_start + PE_HEADER_BASE_OF_DATA_OFFSET + 4;
        Ok(self.0.len() >= end && (pe_opt_start + size_of_optional) >= end)
    }

    fn assert_has_coff_standard_fields(&self) -> Result<(), PeFileError> {
        match self.has_coff_standard_fields()? {
            true => Ok(()),
            false => Err(PeFileError::PeStandardFieldsNotPresent),
        }
    }

    fn has_windows_specific_fields(&self) -> Result<bool, PeFileError> {
        let pe_start = self.pe_header_address()?;
        let pe_opt_start = pe_start + COFF_HEADER_SIZE;
        let size_of_optional = self.size_of_optional_header()? as usize;
        let end = pe_start + PE_HEADER_NUMBER_OF_RVA_AND_SIZES_OFFSET + 4;
        Ok(self.0.len() >= end && (pe_opt_start + size_of_optional) >= end)
    }

    fn assert_has_windows_specific_fields(&self) -> Result<(), PeFileError> {
        match self.has_windows_specific_fields()? {
            true => Ok(()),
            false => Err(PeFileError::PeWindowsSpecificFieldsNotPresent),
        }
    }

    fn has_pe_data_directories(&self) -> Result<bool, PeFileError> {
        let pe_start = self.pe_header_address()?;
        let pe_opt_start = pe_start + COFF_HEADER_SIZE;
        let size_of_optional = self.size_of_optional_header()? as usize;
        let end = pe_start + PE_HEADER_CLR_RUNTIME_HEADER_OFFSET + 8 + 8; // +8 for null-terminator
        let null_terminator = read_le_offset::<u64>(self.0, end - 8, PeFileError::InvalidPeHeader)?;
        Ok((self.0.len() >= end)
            && ((pe_opt_start + size_of_optional) >= end)
            && null_terminator == 0)
    }

    fn assert_has_pe_data_directories(&self) -> Result<(), PeFileError> {
        match self.has_pe_data_directories()? {
            true => Ok(()),
            false => Err(PeFileError::PeDataDirectoriesNotPresent),
        }
    }

    fn dos_header_signature(&self) -> Result<u16, PeFileError> {
        read_le::<u16>(self.0, PeFileError::InvalidDosHeader)
    }

    fn dos_header(&self) -> Result<&[u8], PeFileError> {
        Ok(&self.0[..DOS_HEADER_SIZE])
    }

    fn dos_stub(&self) -> Result<&[u8], PeFileError> {
        let size = self.pe_header_address()? - DOS_HEADER_SIZE;
        Ok(&self.0[DOS_HEADER_SIZE..DOS_HEADER_SIZE + size])
    }

    fn is_dos_signature_valid(&self) -> Result<(), PeFileError> {
        let signature = self.dos_header_signature()?;
        match signature == DOS_HEADER_SIGNATURE {
            true => Ok(()),
            false => Err(PeFileError::InvalidDosHeader),
        }
    }

    fn pe_header_address(&self) -> Result<usize, PeFileError> {
        read_le_offset::<u32>(
            self.0,
            DOS_HEADER_PE_ADDRESS_OFFSET,
            PeFileError::InvalidDosHeader,
        )
        .map(|addr| addr as usize)
    }

    fn pe_header_signature(&self) -> Result<u32, PeFileError> {
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(self.0, pe_header_offset, PeFileError::InvalidPeHeader)
    }

    fn is_pe_signature_valid(&self) -> Result<(), PeFileError> {
        let signature = self.pe_header_signature()?;
        match signature == PE_HEADER_SIGNATURE {
            true => Ok(()),
            false => Err(PeFileError::InvalidPeHeader),
        }
    }

    fn machine(&self) -> Result<u16, PeFileError> {
        self.assert_has_coff_header()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MACHINE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn number_of_sections(&self) -> Result<u16, PeFileError> {
        self.assert_has_coff_header()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEAFER_NUMBER_OF_SECTIONS_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn time_date_stamp(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_header()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_TIME_DATE_STAMP_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn pointer_to_symbol_table(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_header()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_POINTER_TO_SYMBOL_TABLE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn number_of_symbols(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_header()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_NUMBER_OF_SYMBOLS_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_optional_header(&self) -> Result<u16, PeFileError> {
        self.assert_has_coff_header()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_OPTIONAL_HEADER_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn characteristics(&self) -> Result<u16, PeFileError> {
        self.assert_has_coff_header()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_CHARACTERISTICS_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    // Standard coff fields

    fn magic(&self) -> Result<u16, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MAGIC_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn major_linker_version(&self) -> Result<u8, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u8>(
            self.0,
            pe_header_offset + PE_HEADER_MAJOR_LINKER_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn minor_linker_version(&self) -> Result<u8, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u8>(
            self.0,
            pe_header_offset + PE_HEADER_MINOR_LINKER_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_code(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_CODE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_initialized_data(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_INITIALIZED_DATA_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_uninitialized_data(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_UNINITIALIZED_DATA_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn address_of_entry_point(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_ADDRESS_OF_ENTRY_POINT_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn base_of_code(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_BASE_OF_CODE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn base_of_data(&self) -> Result<u32, PeFileError> {
        self.assert_has_coff_standard_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_BASE_OF_DATA_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    // Windows coff fields

    fn image_base(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_IMAGE_BASE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn section_alignment(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SECTION_ALIGNMENT_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn file_alignment(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_FILE_ALIGNMENT_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn major_operating_system_version(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MAJOR_OPERATING_SYSTEM_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn minor_operating_system_version(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MINOR_OPERATING_SYSTEM_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn major_image_version(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MAJOR_IMAGE_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn minor_image_version(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MINOR_IMAGE_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn major_subsystem_version(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MAJOR_SUBSYSTEM_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn minor_subsystem_version(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_MINOR_SUBSYSTEM_VERSION_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn win32_version_value(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_WIN32_VERSION_VALUE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_image(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_IMAGE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_headers(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_HEADERS_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn checksum(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_CHECKSUM_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn subsystem(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_SUBSYSTEM_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn dll_characteristics(&self) -> Result<u16, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u16>(
            self.0,
            pe_header_offset + PE_HEADER_DLL_CHARACTERISTICS_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_stack_reserve(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_STACK_RESERVE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_stack_commit(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_STACK_COMMIT_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_heap_reserve(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_HEAP_RESERVE_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn size_of_heap_commit(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_SIZE_OF_HEAP_COMMIT_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn loader_flags(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_LOADER_FLAGS_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    fn number_of_rva_and_sizes(&self) -> Result<u32, PeFileError> {
        self.assert_has_windows_specific_fields()?;
        let pe_header_offset = self.pe_header_address()?;
        read_le_offset::<u32>(
            self.0,
            pe_header_offset + PE_HEADER_NUMBER_OF_RVA_AND_SIZES_OFFSET,
            PeFileError::InvalidPeHeader,
        )
    }

    // Data directories

    fn export_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_EXPORT_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn import_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_IMPORT_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn resource_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_RESOURCE_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn exception_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_EXCEPTION_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn certificate_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_CERTIFICATE_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn base_relocation_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_BASE_RELOCATION_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn debug(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_DEBUG_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn architecture_data(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_ARCHITECTURE_DATA_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn global_ptr(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_GLOBAL_PTR_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn tls_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_TLS_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn load_config_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_LOAD_CONFIG_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn bound_import(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_BOUND_IMPORT_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn import_address_table(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_IMPORT_ADDRESS_TABLE_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn delay_import_descriptor(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_DELAY_IMPORT_DESCRIPTOR_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn clr_runtime_header(&self) -> Result<Rva, PeFileError> {
        self.assert_has_pe_data_directories()?;
        let pe_header_offset = self.pe_header_address()?;
        let dir_offset = pe_header_offset + PE_HEADER_CLR_RUNTIME_HEADER_OFFSET;
        let data = &self.0[dir_offset..dir_offset + 8];
        Rva::new(data)
    }

    fn get_section(&self, index: usize) -> Result<Section, PeFileError> {
        let n_sections = self.number_of_sections()? as usize;
        if index >= n_sections {
            return Err(PeFileError::SectionIndexOutOfRange);
        }

        let section_start = self.pe_header_address()?
            + COFF_HEADER_SIZE
            + (self.size_of_optional_header()? as usize)
            + (index * SECTION_SIZE);

        Section::new(&self.0[section_start..section_start + SECTION_SIZE])
    }

    // util

    fn pretty_print(&self) {
        println!("PE File:");
        match self.dos_header_signature() {
            Ok(sig) => println!(
                "  DOS Header Signature: {:#04x} ({}{})",
                sig,
                (sig & 0xFF) as u8 as char,
                (sig >> 8) as u8 as char
            ),
            Err(e) => println!("  Error reading DOS Header Signature: {:?}", e),
        }
        match self.dos_header() {
            Ok(header) => println!("  DOS Header Size: {} bytes", header.len()),
            Err(e) => println!("  Error reading DOS Header: {:?}", e),
        }
        match self.dos_stub() {
            Ok(stub) => println!("  DOS Stub Size: {} bytes", stub.len()),
            Err(e) => println!("  Error reading DOS Stub: {:?}", e),
        }
        match self.pe_header_address() {
            Ok(addr) => println!("  PE Header Address: {addr:#08x}"),
            Err(e) => println!("  Error reading PE Header Address: {:?}", e),
        }

        match self.has_coff_header() {
            Ok(true) => {
                println!("  COFF Header: Present");
                match self.pe_header_signature() {
                    Ok(sig) => println!(
                        "    PE Header Signature: {:#08x} ({}{}{}{})",
                        sig,
                        (sig & 0xFF) as u8 as char,
                        ((sig >> 8) & 0xFF) as u8 as char,
                        ((sig >> 16) & 0xFF) as u8 as char,
                        ((sig >> 24) & 0xFF) as u8 as char
                    ),
                    Err(e) => println!("    Error reading PE Header Signature: {:?}", e),
                }
                match self.machine() {
                    Ok(machine) => println!("    Machine: {machine:#04x}"),
                    Err(e) => println!("    Error reading Machine: {e:?}"),
                }
                match self.number_of_sections() {
                    Ok(num) => println!("    Number of Sections: {num}"),
                    Err(e) => println!("    Error reading Number of Sections: {e:?}"),
                }
                match self.time_date_stamp() {
                    Ok(ts) => println!("    Time Date Stamp: {ts}"),
                    Err(e) => println!("    Error reading Time Date Stamp: {e:?}"),
                }
                match self.pointer_to_symbol_table() {
                    Ok(ptr) => println!("    Pointer to Symbol Table: {ptr:#08x}"),
                    Err(e) => println!("    Error reading Pointer to Symbol Table: {e:?}"),
                }
                match self.number_of_symbols() {
                    Ok(num) => println!("    Number of Symbols: {num}"),
                    Err(e) => println!("    Error reading Number of Symbols: {e:?}"),
                }
                match self.size_of_optional_header() {
                    Ok(size) => println!("    Size of Optional Header: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Optional Header: {e:?}"),
                }
                match self.characteristics() {
                    Ok(chars) => println!("    Characteristics: {chars:#04x}"),
                    Err(e) => println!("    Error reading Characteristics: {e:?}"),
                }
            }
            _ => println!("  COFF Header: Not Present"),
        }

        match self.has_coff_standard_fields() {
            Ok(true) => {
                println!("  COFF Standard Fields: Present");
                match self.magic() {
                    Ok(magic) => println!("    Magic: {magic:#04x}"),
                    Err(e) => println!("    Error reading Magic: {e:?}"),
                }
                match self.major_linker_version() {
                    Ok(ver) => println!("    Major Linker Version: {ver}"),
                    Err(e) => println!("    Error reading Major Linker Version: {e:?}"),
                }
                match self.minor_linker_version() {
                    Ok(ver) => println!("    Minor Linker Version: {ver}"),
                    Err(e) => println!("    Error reading Minor Linker Version: {e:?}"),
                }
                match self.size_of_code() {
                    Ok(size) => println!("    Size of Code: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Code: {e:?}"),
                }
                match self.size_of_initialized_data() {
                    Ok(size) => println!("    Size of Initialized Data: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Initialized Data: {e:?}"),
                }
                match self.size_of_uninitialized_data() {
                    Ok(size) => println!("    Size of Uninitialized Data: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Uninitialized Data: {e:?}"),
                }
                match self.address_of_entry_point() {
                    Ok(addr) => println!("    Address of Entry Point: {addr:#08x}"),
                    Err(e) => println!("    Error reading Address of Entry Point: {e:?}"),
                }
                match self.base_of_code() {
                    Ok(addr) => println!("    Base of Code: {addr:#08x}"),
                    Err(e) => println!("    Error reading Base of Code: {e:?}"),
                }
                match self.base_of_data() {
                    Ok(addr) => println!("    Base of Data: {addr:#08x}"),
                    Err(e) => println!("    Error reading Base of Data: {e:?}"),
                }
            }
            _ => println!("  COFF Standard Fields: Not Present"),
        }

        match self.has_windows_specific_fields() {
            Ok(true) => {
                println!("  Windows Specific Fields: Present");
                match self.image_base() {
                    Ok(base) => println!("    Image Base: {base:#08x}"),
                    Err(e) => println!("    Error reading Image Base: {e:?}"),
                }
                match self.section_alignment() {
                    Ok(align) => println!("    Section Alignment: {align} bytes"),
                    Err(e) => println!("    Error reading Section Alignment: {e:?}"),
                }
                match self.file_alignment() {
                    Ok(align) => println!("    File Alignment: {align} bytes"),
                    Err(e) => println!("    Error reading File Alignment: {e:?}"),
                }
                match self.major_operating_system_version() {
                    Ok(ver) => println!("    Major Operating System Version: {ver}"),
                    Err(e) => println!("    Error reading Major Operating System Version: {e:?}"),
                }
                match self.minor_operating_system_version() {
                    Ok(ver) => println!("    Minor Operating System Version: {ver}"),
                    Err(e) => println!("    Error reading Minor Operating System Version: {e:?}"),
                }
                match self.major_image_version() {
                    Ok(ver) => println!("    Major Image Version: {ver}"),
                    Err(e) => println!("    Error reading Major Image Version: {e:?}"),
                }
                match self.minor_image_version() {
                    Ok(ver) => println!("    Minor Image Version: {ver}"),
                    Err(e) => println!("    Error reading Minor Image Version: {e:?}"),
                }
                match self.major_subsystem_version() {
                    Ok(ver) => println!("    Major Subsystem Version: {ver}"),
                    Err(e) => println!("    Error reading Major Subsystem Version: {e:?}"),
                }
                match self.minor_subsystem_version() {
                    Ok(ver) => println!("    Minor Subsystem Version: {ver}"),
                    Err(e) => println!("    Error reading Minor Subsystem Version: {e:?}"),
                }
                match self.win32_version_value() {
                    Ok(val) => println!("    Win32 Version Value: {val:#08x}"),
                    Err(e) => println!("    Error reading Win32 Version Value: {e:?}"),
                }
                match self.size_of_image() {
                    Ok(size) => println!("    Size of Image: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Image: {e:?}"),
                }
                match self.size_of_headers() {
                    Ok(size) => println!("    Size of Headers: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Headers: {e:?}"),
                }
                match self.checksum() {
                    Ok(sum) => println!("    Checksum: {sum:#08x}"),
                    Err(e) => println!("    Error reading Checksum: {e:?}"),
                }
                match self.subsystem() {
                    Ok(subsys) => println!("    Subsystem: {subsys:#04x}"),
                    Err(e) => println!("    Error reading Subsystem: {e:?}"),
                }
                match self.dll_characteristics() {
                    Ok(chars) => println!("    DLL Characteristics: {chars:#04x}"),
                    Err(e) => println!("    Error reading DLL Characteristics: {e:?}"),
                }
                match self.size_of_stack_reserve() {
                    Ok(size) => println!("    Size of Stack Reserve: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Stack Reserve: {e:?}"),
                }
                match self.size_of_stack_commit() {
                    Ok(size) => println!("    Size of Stack Commit: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Stack Commit: {e:?}"),
                }
                match self.size_of_heap_reserve() {
                    Ok(size) => println!("    Size of Heap Reserve: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Heap Reserve: {e:?}"),
                }
                match self.size_of_heap_commit() {
                    Ok(size) => println!("    Size of Heap Commit: {size} bytes"),
                    Err(e) => println!("    Error reading Size of Heap Commit: {e:?}"),
                }
                match self.loader_flags() {
                    Ok(flags) => println!("    Loader Flags: {flags:#08x}"),
                    Err(e) => println!("    Error reading Loader Flags: {e:?}"),
                }
                match self.number_of_rva_and_sizes() {
                    Ok(num) => println!("    Number of RVA and Sizes: {num}"),
                    Err(e) => println!("    Error reading Number of RVA and Sizes: {e:?}"),
                }
            }
            _ => println!("  Windows Specific Fields: Not Present"),
        }

        match self.has_pe_data_directories() {
            Ok(true) => {
                println!("  PE Data Directories: Present");
                match self.export_table() {
                    Ok(dir) => println!(
                        "    Export Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Export Table: {e:?}"),
                }
                match self.import_table() {
                    Ok(dir) => println!(
                        "    Import Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Import Table: {e:?}"),
                }
                match self.resource_table() {
                    Ok(dir) => println!(
                        "    Resource Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Resource Table: {e:?}"),
                }
                match self.exception_table() {
                    Ok(dir) => println!(
                        "    Exception Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Exception Table: {e:?}"),
                }
                match self.certificate_table() {
                    Ok(dir) => println!(
                        "    Certificate Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Certificate Table: {e:?}"),
                }
                match self.base_relocation_table() {
                    Ok(dir) => println!(
                        "    Base Relocation Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Base Relocation Table: {e:?}"),
                }
                match self.debug() {
                    Ok(dir) => println!(
                        "    Debug: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Debug: {e:?}"),
                }
                match self.architecture_data() {
                    Ok(dir) => println!(
                        "    Architecture Data: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Architecture Data: {e:?}"),
                }
                match self.global_ptr() {
                    Ok(dir) => println!(
                        "    Global Ptr: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Global Ptr: {e:?}"),
                }
                match self.tls_table() {
                    Ok(dir) => println!(
                        "    TLS Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading TLS Table: {e:?}"),
                }
                match self.load_config_table() {
                    Ok(dir) => println!(
                        "    Load Config Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Load Config Table: {e:?}"),
                }
                match self.bound_import() {
                    Ok(dir) => println!(
                        "    Bound Import: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Bound Import: {e:?}"),
                }
                match self.import_address_table() {
                    Ok(dir) => println!(
                        "    Import Address Table: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Import Address Table: {e:?}"),
                }
                match self.delay_import_descriptor() {
                    Ok(dir) => println!(
                        "    Delay Import Descriptor: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading Delay Import Descriptor: {e:?}"),
                }
                match self.clr_runtime_header() {
                    Ok(dir) => println!(
                        "    CLR Runtime Header: {:#08x}, size: {:#08x} bytes",
                        dir.rva(),
                        dir.size()
                    ),
                    Err(e) => println!("    Error reading CLR Runtime Header: {e:?}"),
                }
            }
            _ => println!("  PE Data Directories: Not Present"),
        }

        match self.number_of_sections() {
            Ok(n_sections) => {
                println!("  Sections:");
                for i in 0..n_sections as usize {
                    match self.get_section(i) {
                        Ok(section) => {
                            println!("    Section {i}:");
                            match section.name_str() {
                                Ok(name) => println!("      Name: {}", name),
                                Err(e) => println!("      Error reading Section Name: {:?}", e),
                            }
                            println!("      Virtual Size: {:#08x} bytes", section.virtual_size());
                            println!("      Virtual Address: {:#08x}", section.virtual_address());
                            println!(
                                "      Size of Raw Data: {:#08x} bytes",
                                section.size_of_raw_data()
                            );
                            println!(
                                "      Pointer to Raw Data: {:#08x}",
                                section.pointer_to_raw_data()
                            );
                            println!(
                                "      Pointer to Relocations: {:#08x}",
                                section.pointer_to_relocations()
                            );
                            println!(
                                "      Pointer to Line Numbers: {:#08x}",
                                section.pointer_to_linenumbers()
                            );
                            println!(
                                "      Number of Relocations: {}",
                                section.number_of_relocations()
                            );
                            println!(
                                "      Number of Line Numbers: {}",
                                section.number_of_linenumbers()
                            );
                            println!("      Characteristics: {:#08x}", section.characteristics());
                        }
                        Err(e) => {
                            println!("    Error reading Section {}: {:?}", i, e);
                        }
                    }
                }
            }
            Err(e) => println!("  Error reading Number of Sections: {e:?}"),
        }
    }
}

#[derive(Debug)]
enum PeFileError {
    InvalidDosHeader,
    InvalidPeHeader,
    NotEnoughData,
    PeStandardFieldsNotPresent,
    PeWindowsSpecificFieldsNotPresent,
    PeDataDirectoriesNotPresent,
    SectionIndexOutOfRange,
}

fn main() {
    let test_file = std::fs::read("test.exe").unwrap();

    let pe_file = PeFile::new(&test_file).unwrap();
    pe_file.pretty_print();

    pe_file.has_coff_header().unwrap();
}
