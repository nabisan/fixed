use bin_prot::{BinRead, BinWrite, Full, ReadError, Reader, Writer};

use crate::Fixed;

impl<const D: u32> BinWrite for Fixed<D> {
    fn size(&self) -> usize {
        self.raw().size()
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Full> {
        self.raw().write(w)
    }
}

impl<const D: u32> BinRead<'_> for Fixed<D> {
    fn read(r: &mut Reader<'_>) -> Result<Self, ReadError> {
        i64::read(r).map(Self::from_raw)
    }
}
