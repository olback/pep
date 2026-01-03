use crate::BitFlags;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Characteristics(BitFlags<u16>);

impl Characteristics {
    /// Image only, Windows CE, and Microsoft Windows NT and later. This
    /// indicates that the file does not contain base relocations and must
    /// therefore be loaded at its preferred base address.
    pub const IMAGE_FILE_RELOCS_STRIPPED: u16 = 0x0001;

    /// Image only. This indicates that the image file is valid and can be run.
    /// If this flag is not set, it indicates a linker error.
    pub const IMAGE_FILE_EXECUTABLE_IMAGE: u16 = 0x0002;

    /// COFF line numbers have been removed. This flag is deprecated and should be zero.
    pub const IMAGE_FILE_LINE_NUMS_STRIPPED: u16 = 0x0004;

    /// COFF symbol table entries for local symbols have been removed.
    /// This flag is deprecated and should be zero.
    pub const IMAGE_FILE_LOCAL_SYMS_STRIPPED: u16 = 0x0008;

    /// Obsolete. Aggressively trim working set. This flag is deprecated for
    /// Windows 2000 and later and must be zero.
    pub const IMAGE_FILE_AGGRESSIVE_WS_TRIM: u16 = 0x0010;

    /// Application can handle > 2-GB addresses.
    pub const IMAGE_FILE_LARGE_ADDRESS_AWARE: u16 = 0x0020;

    /// This flag is reserved for future use.
    pub const IMAGE_FILE_RESERVED_0040: u16 = 0x0040;

    /// Little endian: the least significant bit (LSB) precedes the most
    /// significant bit (MSB) in memory. This flag is deprecated and should be zero.
    pub const IMAGE_FILE_BYTES_REVERSED_LO: u16 = 0x0080;

    /// Machine is based on a 32-bit-word architecture.
    pub const IMAGE_FILE_32BIT_MACHINE: u16 = 0x0100;

    /// Debugging information is removed from the image file.
    pub const IMAGE_FILE_DEBUG_STRIPPED: u16 = 0x0200;

    /// If the image is on removable media, fully load it and copy it to the swap file.
    pub const IMAGE_FILE_REMOVABLE_RUN_FROM_SWAP: u16 = 0x0400;

    /// If the image is on network media, fully load it and copy it to the swap file.
    pub const IMAGE_FILE_NET_RUN_FROM_SWAP: u16 = 0x0800;

    /// The image file is a system file, not a user program.
    pub const IMAGE_FILE_SYSTEM: u16 = 0x1000;

    /// The image file is a dynamic-link library (DLL).
    pub const IMAGE_FILE_DLL: u16 = 0x2000;

    /// The file should be run only on a uniprocessor machine.
    pub const IMAGE_FILE_UP_SYSTEM_ONLY: u16 = 0x4000;

    /// Big endian: the MSB precedes the LSB in memory.
    /// This flag is deprecated and should be zero.
    pub const IMAGE_FILE_BYTES_REVERSED_HI: u16 = 0x8000;

    pub fn new(value: u16) -> Self {
        Characteristics(BitFlags::new(value))
    }

    pub fn is_relocs_stripped(&self) -> bool {
        self.check(Self::IMAGE_FILE_RELOCS_STRIPPED)
    }

    pub fn is_executable_image(&self) -> bool {
        self.check(Self::IMAGE_FILE_EXECUTABLE_IMAGE)
    }

    pub fn is_line_nums_stripped(&self) -> bool {
        self.check(Self::IMAGE_FILE_LINE_NUMS_STRIPPED)
    }

    pub fn is_local_syms_stripped(&self) -> bool {
        self.check(Self::IMAGE_FILE_LOCAL_SYMS_STRIPPED)
    }

    pub fn is_aggressive_ws_trim(&self) -> bool {
        self.check(Self::IMAGE_FILE_AGGRESSIVE_WS_TRIM)
    }

    pub fn is_large_address_aware(&self) -> bool {
        self.check(Self::IMAGE_FILE_LARGE_ADDRESS_AWARE)
    }

    pub fn is_bytes_reversed_lo(&self) -> bool {
        self.check(Self::IMAGE_FILE_BYTES_REVERSED_LO)
    }

    pub fn is_32bit_machine(&self) -> bool {
        self.check(Self::IMAGE_FILE_32BIT_MACHINE)
    }

    pub fn is_debug_stripped(&self) -> bool {
        self.check(Self::IMAGE_FILE_DEBUG_STRIPPED)
    }

    pub fn is_removable_run_from_swap(&self) -> bool {
        self.check(Self::IMAGE_FILE_REMOVABLE_RUN_FROM_SWAP)
    }

    pub fn is_net_run_from_swap(&self) -> bool {
        self.check(Self::IMAGE_FILE_NET_RUN_FROM_SWAP)
    }

    pub fn is_system(&self) -> bool {
        self.check(Self::IMAGE_FILE_SYSTEM)
    }

    pub fn is_dll(&self) -> bool {
        self.check(Self::IMAGE_FILE_DLL)
    }

    pub fn is_up_system_only(&self) -> bool {
        self.check(Self::IMAGE_FILE_UP_SYSTEM_ONLY)
    }

    pub fn is_bytes_reversed_hi(&self) -> bool {
        self.check(Self::IMAGE_FILE_BYTES_REVERSED_HI)
    }
}

impl core::ops::Deref for Characteristics {
    type Target = BitFlags<u16>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl core::fmt::Debug for Characteristics {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list()
            .entries(CharacteristicsDebugIterator {
                characteristics: *self,
                index: 0,
            })
            .finish()
    }
}

struct CharacteristicsDebugIterator {
    characteristics: Characteristics,
    index: usize,
}

impl Iterator for CharacteristicsDebugIterator {
    type Item = &'static str;

    fn next(&mut self) -> Option<Self::Item> {
        // Include all flags here, even reserved ones
        let flags = [
            (
                Characteristics::IMAGE_FILE_RELOCS_STRIPPED,
                "RELOCS_STRIPPED",
            ),
            (
                Characteristics::IMAGE_FILE_EXECUTABLE_IMAGE,
                "EXECUTABLE_IMAGE",
            ),
            (
                Characteristics::IMAGE_FILE_LINE_NUMS_STRIPPED,
                "LINE_NUMS_STRIPPED",
            ),
            (
                Characteristics::IMAGE_FILE_LOCAL_SYMS_STRIPPED,
                "LOCAL_SYMS_STRIPPED",
            ),
            (
                Characteristics::IMAGE_FILE_AGGRESSIVE_WS_TRIM,
                "AGGRESSIVE_WS_TRIM",
            ),
            (
                Characteristics::IMAGE_FILE_LARGE_ADDRESS_AWARE,
                "LARGE_ADDRESS_AWARE",
            ),
            (Characteristics::IMAGE_FILE_RESERVED_0040, "RESERVED_0040"),
            (
                Characteristics::IMAGE_FILE_BYTES_REVERSED_LO,
                "BYTES_REVERSED_LO",
            ),
            (Characteristics::IMAGE_FILE_32BIT_MACHINE, "32BIT_MACHINE"),
            (Characteristics::IMAGE_FILE_DEBUG_STRIPPED, "DEBUG_STRIPPED"),
            (
                Characteristics::IMAGE_FILE_REMOVABLE_RUN_FROM_SWAP,
                "REMOVABLE_RUN_FROM_SWAP",
            ),
            (
                Characteristics::IMAGE_FILE_NET_RUN_FROM_SWAP,
                "NET_RUN_FROM_SWAP",
            ),
            (Characteristics::IMAGE_FILE_SYSTEM, "SYSTEM"),
            (Characteristics::IMAGE_FILE_DLL, "DLL"),
            (Characteristics::IMAGE_FILE_UP_SYSTEM_ONLY, "UP_SYSTEM_ONLY"),
            (
                Characteristics::IMAGE_FILE_BYTES_REVERSED_HI,
                "BYTES_REVERSED_HI",
            ),
        ];

        while self.index < flags.len() {
            let (flag, name) = flags[self.index];
            self.index += 1;
            if self.characteristics.check(flag) {
                return Some(name);
            }
        }
        None
    }
}
