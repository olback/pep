pub trait BitFlagsImpl:
    Sized
    + Copy
    + core::ops::BitAnd<Output = Self>
    + PartialEq
    + core::fmt::Binary
    + core::default::Default
{
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BitFlags<T: BitFlagsImpl>(T);

impl<T: BitFlagsImpl> BitFlags<T> {
    pub fn new(value: T) -> Self {
        BitFlags(value)
    }

    pub fn check(&self, flag: T) -> bool {
        self.0 & flag == flag
    }
}

impl<T: BitFlagsImpl> core::ops::Deref for BitFlags<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: BitFlagsImpl> core::fmt::Display for BitFlags<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let width = core::mem::size_of::<T>() * 8;
        write!(f, "{:0width$b}", self.0, width = width)
    }
}

impl<T: BitFlagsImpl> core::fmt::Debug for BitFlags<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // let width = core::mem::size_of::<T>() * 8;
        // write!(f, "{:0width$b}", self.0, width = width)
        write!(f, "{self}")
    }
}

impl<T: BitFlagsImpl> Default for BitFlags<T> {
    fn default() -> Self {
        BitFlags(T::default())
    }
}

impl BitFlagsImpl for u16 {}
impl BitFlagsImpl for u32 {}
