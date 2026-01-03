#[repr(u16)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Magic {
    Pe32 = 0x10b,
    Pe32Plus = 0x20b,
}

impl TryFrom<u16> for Magic {
    type Error = crate::Error;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0x10b => Ok(Magic::Pe32),
            0x20b => Ok(Magic::Pe32Plus),
            _ => Err(Self::Error::InvalidPeMagic(value)),
        }
    }
}
