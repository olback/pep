#[derive(Debug)]
pub enum Error {
    NotEnoughData,
    TooMuchData,
    InvalidDosSignature,
    InvalidCoffSignature,
    InvalidMachineType(u16),
    InvalidPeMagic(u16),
    InvalidPeFile,
    UnknownSubsystem(u16),
    SectionIndexOutOfBounds(usize),
    InvalidDataFrameSize,
}

pub type PeResult<T> = core::result::Result<T, Error>;
