use bin_prot::{BinRead, BinShape, BinWrite, Full, ReadError, Reader, Shape, Writer};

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

const UUID: [&str; 19] = [
    "fixed<0>",
    "fixed<1>",
    "fixed<2>",
    "fixed<3>",
    "fixed<4>",
    "fixed<5>",
    "fixed<6>",
    "fixed<7>",
    "fixed<8>",
    "fixed<9>",
    "fixed<10>",
    "fixed<11>",
    "fixed<12>",
    "fixed<13>",
    "fixed<14>",
    "fixed<15>",
    "fixed<16>",
    "fixed<17>",
    "fixed<18>",
];

impl<const D: u32> BinShape for Fixed<D> {
    fn shape() -> Shape {
        let () = Self::VALID;
        Shape::Annotate(UUID[D as usize], Box::new(i64::shape()))
    }
}
