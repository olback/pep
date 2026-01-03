#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SectionHeaderFlags(crate::BitFlags<u32>);

impl SectionHeaderFlags {
    /// Reserved for future use.
    // pub const IMAGE_SCN_RESERVED_00000000: u32 = 0x00000000;
    /// Reserved for future use.
    pub const IMAGE_SCN_RESERVED_00000001: u32 = 0x00000001;
    /// Reserved for future use.
    pub const IMAGE_SCN_RESERVED_00000002: u32 = 0x00000002;
    /// Reserved for future use.
    pub const IMAGE_SCN_RESERVED_00000004: u32 = 0x00000004;

    /// The section should not be padded to the next boundary.
    /// Obsolete; replaced by IMAGE_SCN_ALIGN_1BYTES. Valid only for object files.
    pub const IMAGE_SCN_TYPE_NO_PAD: u32 = 0x00000008;

    /// Reserved for future use.
    pub const IMAGE_SCN_RESERVED_00000010: u32 = 0x00000010;

    /// The section contains executable code.
    pub const IMAGE_SCN_CNT_CODE: u32 = 0x00000020;

    /// The section contains initialized data.
    pub const IMAGE_SCN_CNT_INITIALIZED_DATA: u32 = 0x00000040;

    /// The section contains uninitialized data.
    pub const IMAGE_SCN_CNT_UNINITIALIZED_DATA: u32 = 0x00000080;

    /// Reserved for future use.
    pub const IMAGE_SCN_LNK_OTHER: u32 = 0x00000100;

    /// The section contains comments or other information. Valid for object files only.
    pub const IMAGE_SCN_LNK_INFO: u32 = 0x00000200;

    /// Reserved for future use.
    pub const IMAGE_SCN_RESERVED_00000400: u32 = 0x00000400;

    /// The section will not become part of the image. Valid only for object files.
    pub const IMAGE_SCN_LNK_REMOVE: u32 = 0x00000800;

    /// The section contains COMDAT data. Valid only for object files.
    pub const IMAGE_SCN_LNK_COMDAT: u32 = 0x00001000;

    /// The section contains data referenced through the global pointer (GP).
    pub const IMAGE_SCN_GPREL: u32 = 0x00008000;

    /// Reserved for future use.
    pub const IMAGE_SCN_MEM_PURGEABLE: u32 = 0x00020000;
    /// Reserved for future use.
    pub const IMAGE_SCN_MEM_16BIT: u32 = 0x00020000;
    /// Reserved for future use.
    pub const IMAGE_SCN_MEM_LOCKED: u32 = 0x00040000;
    /// Reserved for future use.
    pub const IMAGE_SCN_MEM_PRELOAD: u32 = 0x00080000;

    // Alignment flags (Valid only for object files)
    pub const IMAGE_SCN_ALIGN_1BYTES: u32 = 0x00100000;
    pub const IMAGE_SCN_ALIGN_2BYTES: u32 = 0x00200000;
    pub const IMAGE_SCN_ALIGN_4BYTES: u32 = 0x00300000;
    pub const IMAGE_SCN_ALIGN_8BYTES: u32 = 0x00400000;
    pub const IMAGE_SCN_ALIGN_16BYTES: u32 = 0x00500000;
    pub const IMAGE_SCN_ALIGN_32BYTES: u32 = 0x00600000;
    pub const IMAGE_SCN_ALIGN_64BYTES: u32 = 0x00700000;
    pub const IMAGE_SCN_ALIGN_128BYTES: u32 = 0x00800000;
    pub const IMAGE_SCN_ALIGN_256BYTES: u32 = 0x00900000;
    pub const IMAGE_SCN_ALIGN_512BYTES: u32 = 0x00A00000;
    pub const IMAGE_SCN_ALIGN_1024BYTES: u32 = 0x00B00000;
    pub const IMAGE_SCN_ALIGN_2048BYTES: u32 = 0x00C00000;
    pub const IMAGE_SCN_ALIGN_4096BYTES: u32 = 0x00D00000;
    pub const IMAGE_SCN_ALIGN_8192BYTES: u32 = 0x00E00000;

    /// The section contains extended relocations.
    pub const IMAGE_SCN_LNK_NRELOC_OVFL: u32 = 0x01000000;

    /// The section can be discarded as needed.
    pub const IMAGE_SCN_MEM_DISCARDABLE: u32 = 0x02000000;

    /// The section cannot be cached.
    pub const IMAGE_SCN_MEM_NOT_CACHED: u32 = 0x04000000;

    /// The section is not pageable.
    pub const IMAGE_SCN_MEM_NOT_PAGED: u32 = 0x08000000;

    /// The section can be shared in memory.
    pub const IMAGE_SCN_MEM_SHARED: u32 = 0x10000000;

    /// The section can be executed as code.
    pub const IMAGE_SCN_MEM_EXECUTE: u32 = 0x20000000;

    /// The section can be read.
    pub const IMAGE_SCN_MEM_READ: u32 = 0x40000000;

    /// The section can be written to.
    pub const IMAGE_SCN_MEM_WRITE: u32 = 0x80000000;

    pub fn new(value: u32) -> Self {
        SectionHeaderFlags(crate::BitFlags::new(value))
    }

    pub fn is_type_no_pad(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_TYPE_NO_PAD)
    }

    pub fn is_cnt_code(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_CNT_CODE)
    }

    pub fn is_cnt_initialized_data(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_CNT_INITIALIZED_DATA)
    }

    pub fn is_cnt_uninitialized_data(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_CNT_UNINITIALIZED_DATA)
    }

    pub fn is_lnk_other(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_LNK_OTHER)
    }

    pub fn is_lnk_info(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_LNK_INFO)
    }

    pub fn is_lnk_remove(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_LNK_REMOVE)
    }

    pub fn is_lnk_comdat(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_LNK_COMDAT)
    }

    pub fn is_scn_gprel(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_GPREL)
    }

    pub fn is_scn_mem_purgeable(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_PURGEABLE)
    }

    pub fn is_scn_mem_16bit(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_16BIT)
    }

    pub fn is_scn_mem_locked(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_LOCKED)
    }

    pub fn is_scn_mem_preload(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_PRELOAD)
    }

    pub fn is_scn_align_1bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_1BYTES)
    }

    pub fn is_scn_align_2bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_2BYTES)
    }

    pub fn is_scn_align_4bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_4BYTES)
    }

    pub fn is_scn_align_8bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_8BYTES)
    }

    pub fn is_scn_align_16bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_16BYTES)
    }

    pub fn is_scn_align_32bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_32BYTES)
    }

    pub fn is_scn_align_64bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_64BYTES)
    }

    pub fn is_scn_align_128bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_128BYTES)
    }

    pub fn is_scn_align_256bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_256BYTES)
    }

    pub fn is_scn_align_512bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_512BYTES)
    }

    pub fn is_scn_align_1024bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_1024BYTES)
    }

    pub fn is_scn_align_2048bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_2048BYTES)
    }

    pub fn is_scn_align_4096bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_4096BYTES)
    }

    pub fn is_scn_align_8192bytes(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_ALIGN_8192BYTES)
    }

    pub fn is_lnk_nreloc_ovfl(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_LNK_NRELOC_OVFL)
    }

    pub fn is_mem_discardable(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_DISCARDABLE)
    }

    pub fn is_mem_not_cached(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_NOT_CACHED)
    }

    pub fn is_mem_not_paged(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_NOT_PAGED)
    }

    pub fn is_mem_shared(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_SHARED)
    }

    pub fn is_mem_execute(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_EXECUTE)
    }

    pub fn is_mem_read(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_READ)
    }

    pub fn is_mem_write(&self) -> bool {
        self.0.check(Self::IMAGE_SCN_MEM_WRITE)
    }
}

impl core::ops::Deref for SectionHeaderFlags {
    type Target = crate::BitFlags<u32>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// Dedbug impl to print flag names
impl core::fmt::Debug for SectionHeaderFlags {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list()
            .entries(SectionHeaderFlagsDebugIterator {
                flags: *self,
                index: 0,
            })
            .finish()
    }
}

struct SectionHeaderFlagsDebugIterator {
    flags: SectionHeaderFlags,
    index: usize,
}

impl Iterator for SectionHeaderFlagsDebugIterator {
    type Item = &'static str;

    fn next(&mut self) -> Option<Self::Item> {
        let flag_names = [
            // (
            //     SectionHeaderFlags::IMAGE_SCN_RESERVED_00000000,
            //     "IMAGE_SCN_RESERVED_00000000",
            // ),
            (
                SectionHeaderFlags::IMAGE_SCN_RESERVED_00000001,
                "IMAGE_SCN_RESERVED_00000001",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_RESERVED_00000002,
                "IMAGE_SCN_RESERVED_00000002",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_RESERVED_00000004,
                "IMAGE_SCN_RESERVED_00000004",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_TYPE_NO_PAD,
                "IMAGE_SCN_TYPE_NO_PAD",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_RESERVED_00000010,
                "IMAGE_SCN_RESERVED_00000010",
            ),
            (SectionHeaderFlags::IMAGE_SCN_CNT_CODE, "IMAGE_SCN_CNT_CODE"),
            (
                SectionHeaderFlags::IMAGE_SCN_CNT_INITIALIZED_DATA,
                "IMAGE_SCN_CNT_INITIALIZED_DATA",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_CNT_UNINITIALIZED_DATA,
                "IMAGE_SCN_CNT_UNINITIALIZED_DATA",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_LNK_OTHER,
                "IMAGE_SCN_LNK_OTHER",
            ),
            (SectionHeaderFlags::IMAGE_SCN_LNK_INFO, "IMAGE_SCN_LNK_INFO"),
            (
                SectionHeaderFlags::IMAGE_SCN_RESERVED_00000400,
                "IMAGE_SCN_RESERVED_00000400",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_LNK_REMOVE,
                "IMAGE_SCN_LNK_REMOVE",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_LNK_COMDAT,
                "IMAGE_SCN_LNK_COMDAT",
            ),
            (SectionHeaderFlags::IMAGE_SCN_GPREL, "IMAGE_SCN_GPREL"),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_PURGEABLE,
                "IMAGE_SCN_MEM_PURGEABLE",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_16BIT,
                "IMAGE_SCN_MEM_16BIT",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_LOCKED,
                "IMAGE_SCN_MEM_LOCKED",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_PRELOAD,
                "IMAGE_SCN_MEM_PRELOAD",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_1BYTES,
                "IMAGE_SCN_ALIGN_1BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_2BYTES,
                "IMAGE_SCN_ALIGN_2BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_4BYTES,
                "IMAGE_SCN_ALIGN_4BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_8BYTES,
                "IMAGE_SCN_ALIGN_8BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_16BYTES,
                "IMAGE_SCN_ALIGN_16BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_32BYTES,
                "IMAGE_SCN_ALIGN_32BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_64BYTES,
                "IMAGE_SCN_ALIGN_64BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_128BYTES,
                "IMAGE_SCN_ALIGN_128BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_256BYTES,
                "IMAGE_SCN_ALIGN_256BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_512BYTES,
                "IMAGE_SCN_ALIGN_512BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_1024BYTES,
                "IMAGE_SCN_ALIGN_1024BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_2048BYTES,
                "IMAGE_SCN_ALIGN_2048BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_4096BYTES,
                "IMAGE_SCN_ALIGN_4096BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_ALIGN_8192BYTES,
                "IMAGE_SCN_ALIGN_8192BYTES",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_LNK_NRELOC_OVFL,
                "IMAGE_SCN_LNK_NRELOC_OVFL",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_DISCARDABLE,
                "IMAGE_SCN_MEM_DISCARDABLE",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_NOT_CACHED,
                "IMAGE_SCN_MEM_NOT_CACHED",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_NOT_PAGED,
                "IMAGE_SCN_MEM_NOT_PAGED",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_SHARED,
                "IMAGE_SCN_MEM_SHARED",
            ),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_EXECUTE,
                "IMAGE_SCN_MEM_EXECUTE",
            ),
            (SectionHeaderFlags::IMAGE_SCN_MEM_READ, "IMAGE_SCN_MEM_READ"),
            (
                SectionHeaderFlags::IMAGE_SCN_MEM_WRITE,
                "IMAGE_SCN_MEM_WRITE",
            ),
        ];
        while self.index < flag_names.len() {
            let (flag_value, flag_name) = flag_names[self.index];
            self.index += 1;
            if self.flags.0.check(flag_value) {
                return Some(flag_name);
            }
        }
        None
    }
}
