#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DllCharacteristics(crate::BitFlags<u16>);

impl DllCharacteristics {
    /// Reserved, must be zero.
    pub const IMAGE_DLLCHARACTERISTICS_RESERVED_0001: u16 = 0x0001;

    /// Reserved, must be zero.
    pub const IMAGE_DLLCHARACTERISTICS_RESERVED_0002: u16 = 0x0002;

    /// Reserved, must be zero.
    pub const IMAGE_DLLCHARACTERISTICS_RESERVED_0004: u16 = 0x0004;

    /// Reserved, must be zero.
    pub const IMAGE_DLLCHARACTERISTICS_RESERVED_0008: u16 = 0x0008;

    /// Image can handle a high entropy 64-bit virtual address space.
    pub const IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA: u16 = 0x0020;

    /// DLL can be relocated at load time.
    pub const IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE: u16 = 0x0040;

    /// Code Integrity checks are enforced.
    pub const IMAGE_DLLCHARACTERISTICS_FORCE_INTEGRITY: u16 = 0x0080;

    /// Image is NX (No-Execute) compatible.
    pub const IMAGE_DLLCHARACTERISTICS_NX_COMPAT: u16 = 0x0100;

    /// Isolation aware, but do not isolate the image.
    pub const IMAGE_DLLCHARACTERISTICS_NO_ISOLATION: u16 = 0x0200;

    /// Does not use structured exception (SE) handling. No SE handler may be called in this image.
    pub const IMAGE_DLLCHARACTERISTICS_NO_SEH: u16 = 0x0400;

    /// Do not bind the image.
    pub const IMAGE_DLLCHARACTERISTICS_NO_BIND: u16 = 0x0800;

    /// Image must execute in an AppContainer.
    pub const IMAGE_DLLCHARACTERISTICS_APPCONTAINER: u16 = 0x1000;

    /// A WDM (Windows Driver Model) driver.
    pub const IMAGE_DLLCHARACTERISTICS_WDM_DRIVER: u16 = 0x2000;

    /// Image supports Control Flow Guard.
    pub const IMAGE_DLLCHARACTERISTICS_GUARD_CF: u16 = 0x4000;

    /// Terminal Server aware.
    pub const IMAGE_DLLCHARACTERISTICS_TERMINAL_SERVER_AWARE: u16 = 0x8000;

    pub fn new(value: u16) -> Self {
        DllCharacteristics(crate::BitFlags::new(value))
    }

    pub fn is_high_entropy(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA)
    }

    pub fn is_dynamic_base(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE)
    }

    pub fn is_force_integrity(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_FORCE_INTEGRITY)
    }

    pub fn is_nx_compat(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_NX_COMPAT)
    }

    pub fn is_no_isolation(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_NO_ISOLATION)
    }

    pub fn is_no_seh(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_NO_SEH)
    }

    pub fn is_no_bind(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_NO_BIND)
    }

    pub fn is_appcontainer(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_APPCONTAINER)
    }

    pub fn is_wdm_driver(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_WDM_DRIVER)
    }

    pub fn is_guard_cf(&self) -> bool {
        self.0.check(Self::IMAGE_DLLCHARACTERISTICS_GUARD_CF)
    }

    pub fn is_terminal_server_aware(&self) -> bool {
        self.0
            .check(Self::IMAGE_DLLCHARACTERISTICS_TERMINAL_SERVER_AWARE)
    }
}

impl core::ops::Deref for DllCharacteristics {
    type Target = crate::BitFlags<u16>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl core::fmt::Debug for DllCharacteristics {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list()
            .entries(DllCharacteristicsDebugIterator {
                dll_characteristics: *self,
                index: 0,
            })
            .finish()
    }
}

struct DllCharacteristicsDebugIterator {
    dll_characteristics: DllCharacteristics,
    index: usize,
}

impl Iterator for DllCharacteristicsDebugIterator {
    type Item = &'static str;

    fn next(&mut self) -> Option<Self::Item> {
        // Inlucde all flags here, even reserved ones
        let flags = [
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_RESERVED_0001,
                "RESERVED_0001",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_RESERVED_0002,
                "RESERVED_0002",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_RESERVED_0004,
                "RESERVED_0004",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_RESERVED_0008,
                "RESERVED_0008",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA,
                "HIGH_ENTROPY_VA",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE,
                "DYNAMIC_BASE",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_FORCE_INTEGRITY,
                "FORCE_INTEGRITY",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_NX_COMPAT,
                "NX_COMPAT",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_NO_ISOLATION,
                "NO_ISOLATION",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_NO_SEH,
                "NO_SEH",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_NO_BIND,
                "NO_BIND",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_APPCONTAINER,
                "APPCONTAINER",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_WDM_DRIVER,
                "WDM_DRIVER",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_GUARD_CF,
                "GUARD_CF",
            ),
            (
                DllCharacteristics::IMAGE_DLLCHARACTERISTICS_TERMINAL_SERVER_AWARE,
                "TERMINAL_SERVER_AWARE",
            ),
        ];

        while self.index < flags.len() {
            let (flag, name) = flags[self.index];
            self.index += 1;
            if self.dll_characteristics.0.check(flag) {
                return Some(name);
            }
        }
        None
    }
}
