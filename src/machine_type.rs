#[repr(u16)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MachineType {
    /// The content of this field is assumed to be applicable to any machine type
    Unknown = 0x0,
    /// Alpha AXP, 32-bit address space
    Alpha = 0x184,
    /// Alpha 64, 64-bit address space (Same as AXP 64)
    Alpha64 = 0x284,
    /// Matsushita AM33
    Am33 = 0x1d3,
    /// x64
    Amd64 = 0x8664,
    /// ARM little endian
    Arm = 0x1c0,
    /// ARM64 little endian
    Arm64 = 0xaa64,
    /// ABI that enables interoperability between native ARM64 and emulated x64 code.
    Arm64Ec = 0xa641,
    /// Binary format that allows both native ARM64 and ARM64EC code to coexist.
    Arm64X = 0xa64e,
    /// ARM Thumb-2 little endian
    ArmNt = 0x1c4,
    /// EFI byte code
    Ebc = 0xebc,
    /// Intel 386 or later processors and compatible processors
    I386 = 0x14c,
    /// Intel Itanium processor family
    Ia64 = 0x200,
    /// LoongArch 32-bit processor family
    LoongArch32 = 0x6232,
    /// LoongArch 64-bit processor family
    LoongArch64 = 0x6264,
    /// Mitsubishi M32R little endian
    M32R = 0x9041,
    /// MIPS16
    Mips16 = 0x266,
    /// MIPS with FPU
    MipsFpu = 0x366,
    /// MIPS16 with FPU
    MipsFpu16 = 0x466,
    /// Power PC little endian
    PowerPc = 0x1f0,
    /// Power PC with floating point support
    PowerPcFp = 0x1f1,
    /// MIPS I compatible 32-bit big endian
    R3000Be = 0x160,
    /// MIPS I compatible 32-bit little endian
    R3000 = 0x162,
    /// MIPS III compatible 64-bit little endian
    R4000 = 0x166,
    /// MIPS IV compatible 64-bit little endian
    R10000 = 0x168,
    /// RISC-V 32-bit address space
    RiscV32 = 0x5032,
    /// RISC-V 64-bit address space
    RiscV64 = 0x5064,
    /// RISC-V 128-bit address space
    RiscV128 = 0x5128,
    /// Hitachi SH3
    Sh3 = 0x1a2,
    /// Hitachi SH3 DSP
    Sh3Dsp = 0x1a3,
    /// Hitachi SH4
    Sh4 = 0x1a6,
    /// Hitachi SH5
    Sh5 = 0x1a8,
    /// Thumb
    Thumb = 0x1c2,
    /// MIPS little-endian WCE v2
    WceMipsV2 = 0x169,
}

impl TryFrom<u16> for MachineType {
    type Error = crate::Error;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0x0 => Ok(MachineType::Unknown),
            0x184 => Ok(MachineType::Alpha),
            0x284 => Ok(MachineType::Alpha64),
            0x1d3 => Ok(MachineType::Am33),
            0x8664 => Ok(MachineType::Amd64),
            0x1c0 => Ok(MachineType::Arm),
            0xaa64 => Ok(MachineType::Arm64),
            0xa641 => Ok(MachineType::Arm64Ec),
            0xa64e => Ok(MachineType::Arm64X),
            0x1c4 => Ok(MachineType::ArmNt),
            0xebc => Ok(MachineType::Ebc),
            0x14c => Ok(MachineType::I386),
            0x200 => Ok(MachineType::Ia64),
            0x6232 => Ok(MachineType::LoongArch32),
            0x6264 => Ok(MachineType::LoongArch64),
            0x9041 => Ok(MachineType::M32R),
            0x266 => Ok(MachineType::Mips16),
            0x366 => Ok(MachineType::MipsFpu),
            0x466 => Ok(MachineType::MipsFpu16),
            0x1f0 => Ok(MachineType::PowerPc),
            0x1f1 => Ok(MachineType::PowerPcFp),
            0x160 => Ok(MachineType::R3000Be),
            0x162 => Ok(MachineType::R3000),
            0x166 => Ok(MachineType::R4000),
            0x168 => Ok(MachineType::R10000),
            0x5032 => Ok(MachineType::RiscV32),
            0x5064 => Ok(MachineType::RiscV64),
            0x5128 => Ok(MachineType::RiscV128),
            0x1a2 => Ok(MachineType::Sh3),
            0x1a3 => Ok(MachineType::Sh3Dsp),
            0x1a6 => Ok(MachineType::Sh4),
            0x1a8 => Ok(MachineType::Sh5),
            0x1c2 => Ok(MachineType::Thumb),
            0x169 => Ok(MachineType::WceMipsV2),
            _ => Err(Self::Error::InvalidMachineType(value)),
        }
    }
}
